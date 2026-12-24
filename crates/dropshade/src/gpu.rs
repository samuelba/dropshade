//! The GPU that draws the terminal. iced asks wgpu for the high-performance adapter unless
//! `WGPU_POWER_PREF` names another, so that variable carries `window.gpu` to it. `WGPU_BACKEND`
//! likewise keeps it off software Vulkan on X11.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use dropshade_config::Gpu;
use iced::wgpu::{Backends, DeviceType, Instance, InstanceDescriptor, InstanceFlags};

const POWER_PREF_ENV: &str = "WGPU_POWER_PREF";
const BACKEND_ENV: &str = "WGPU_BACKEND";
/// What wgpu uses on Linux when `WGPU_BACKEND` is unset. An empty value would allow none.
const DEFAULT_BACKENDS: &str = "vulkan,gl";

static POWER_PREF_SET_HERE: AtomicBool = AtomicBool::new(false);
static BACKEND_SET_HERE: AtomicBool = AtomicBool::new(false);

/// Points iced at the GPU in `window.gpu`, unless the environment already names one.
#[expect(
    unsafe_code,
    reason = "setting an environment variable is unsafe while other threads may read it"
)]
pub fn select(config_path: Option<&Path>) {
    let gpu = config_path
        .and_then(|path| dropshade_config::load(path).ok())
        .map(|config| config.window.gpu)
        .unwrap_or_default();
    let Some(value) = power_preference(gpu, std::env::var_os(POWER_PREF_ENV).is_some()) else {
        return;
    };
    // SAFETY: run calls this before the event loop or any other thread starts.
    unsafe { std::env::set_var(POWER_PREF_ENV, value) };
    POWER_PREF_SET_HERE.store(true, Ordering::Relaxed);
    tracing::debug!(gpu = gpu.as_str(), "selected the GPU");
}

/// Points iced at OpenGL on X11 when Vulkan only has a software driver. Mesa's, before 24.1,
/// presents every frame with a depth of 24, which X11 rejects for a transparent window (depth
/// 32), so the window stays black.
#[expect(
    unsafe_code,
    reason = "setting an environment variable is unsafe while other threads may read it"
)]
pub fn avoid_software_vulkan() {
    if std::env::var_os(BACKEND_ENV).is_some()
        || !on_x11(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
        || !only_software(&vulkan_devices())
    {
        return;
    }
    // SAFETY: run calls this before the event loop or any other thread starts, and the threads
    // of the software driver ended with the instance in vulkan_devices.
    unsafe { std::env::set_var(BACKEND_ENV, "gl") };
    BACKEND_SET_HERE.store(true, Ordering::Relaxed);
    tracing::debug!("Vulkan only has a software driver; using OpenGL");
}

/// Whether winit opens its window on X11: it prefers Wayland where both are set.
fn on_x11(is_set: impl Fn(&str) -> bool) -> bool {
    is_set("DISPLAY") && !is_set("WAYLAND_DISPLAY") && !is_set("WAYLAND_SOCKET")
}

fn vulkan_devices() -> Vec<DeviceType> {
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::VULKAN,
        flags: InstanceFlags::empty(),
        ..InstanceDescriptor::default()
    });
    instance
        .enumerate_adapters(Backends::VULKAN)
        .iter()
        .map(|adapter| adapter.get_info().device_type)
        .collect()
}

fn only_software(devices: &[DeviceType]) -> bool {
    !devices.is_empty() && devices.iter().all(|device| *device == DeviceType::Cpu)
}

/// The `WGPU_POWER_PREF` value for `gpu`, or `None` to keep iced's choice (the discrete GPU) or
/// the one the environment names.
fn power_preference(gpu: Gpu, in_environment: bool) -> Option<&'static str> {
    match gpu {
        Gpu::Integrated if !in_environment => Some("low"),
        Gpu::Integrated | Gpu::Discrete => None,
    }
}

/// `env` for a shell, which inherits Dropshade's environment: what Dropshade set for itself goes
/// back to a value that means the same to wgpu as an unset one.
pub fn shell_env(env: HashMap<String, String>) -> HashMap<String, String> {
    let env = neutralize(
        env,
        POWER_PREF_ENV,
        "",
        POWER_PREF_SET_HERE.load(Ordering::Relaxed),
    );
    neutralize(
        env,
        BACKEND_ENV,
        DEFAULT_BACKENDS,
        BACKEND_SET_HERE.load(Ordering::Relaxed),
    )
}

fn neutralize(
    mut env: HashMap<String, String>,
    name: &str,
    neutral: &str,
    set_here: bool,
) -> HashMap<String, String> {
    if set_here {
        env.entry(name.to_owned())
            .or_insert_with(|| neutral.to_owned());
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrated_asks_for_low_power() {
        assert_eq!(power_preference(Gpu::Integrated, false), Some("low"));
    }

    #[test]
    fn discrete_keeps_the_iced_default() {
        assert_eq!(power_preference(Gpu::Discrete, false), None);
    }

    #[test]
    fn environment_overrides_the_setting() {
        assert_eq!(power_preference(Gpu::Integrated, true), None);
        assert_eq!(power_preference(Gpu::Discrete, true), None);
    }

    #[test]
    fn shells_get_a_neutral_value_only_when_dropshade_set_one() {
        let env = neutralize(HashMap::new(), BACKEND_ENV, DEFAULT_BACKENDS, true);
        assert_eq!(env[BACKEND_ENV], DEFAULT_BACKENDS);
        assert!(neutralize(HashMap::new(), BACKEND_ENV, DEFAULT_BACKENDS, false).is_empty());
    }

    #[test]
    fn a_preference_in_terminal_env_reaches_the_shell() {
        let env = HashMap::from([(POWER_PREF_ENV.to_owned(), "high".to_owned())]);
        let kept = neutralize(env, POWER_PREF_ENV, "", true);
        assert_eq!(kept[POWER_PREF_ENV], "high");
    }

    #[test]
    fn the_neutral_backends_are_all_of_linux() {
        assert_eq!(
            Backends::from_comma_list(DEFAULT_BACKENDS),
            Backends::VULKAN | Backends::GL
        );
    }

    #[test]
    fn only_a_software_driver_counts_as_software() {
        assert!(only_software(&[DeviceType::Cpu]));
        assert!(!only_software(&[DeviceType::DiscreteGpu, DeviceType::Cpu]));
        assert!(!only_software(&[DeviceType::VirtualGpu]));
        assert!(!only_software(&[]));
    }

    #[test]
    fn wayland_wins_over_x11() {
        assert!(on_x11(|name| name == "DISPLAY"));
        assert!(!on_x11(|name| name != "WAYLAND_SOCKET"));
        assert!(!on_x11(|_| false));
    }
}

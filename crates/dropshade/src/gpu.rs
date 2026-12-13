//! The GPU that draws the terminal. iced asks wgpu for the high-performance adapter unless
//! `WGPU_POWER_PREF` names another, so that variable carries `window.gpu` to it.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use dropshade_config::Gpu;

const POWER_PREF_ENV: &str = "WGPU_POWER_PREF";

static SET_HERE: AtomicBool = AtomicBool::new(false);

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
    SET_HERE.store(true, Ordering::Relaxed);
    tracing::debug!(gpu = gpu.as_str(), "selected the GPU");
}

/// The `WGPU_POWER_PREF` value for `gpu`, or `None` to keep iced's choice (the discrete GPU) or
/// the one the environment names.
fn power_preference(gpu: Gpu, in_environment: bool) -> Option<&'static str> {
    match gpu {
        Gpu::Integrated if !in_environment => Some("low"),
        Gpu::Integrated | Gpu::Discrete => None,
    }
}

/// `env` for a shell, which inherits Dropshade's environment: a preference Dropshade set for
/// itself is blanked, and wgpu ignores an empty one.
pub fn shell_env(env: HashMap<String, String>) -> HashMap<String, String> {
    blank_preference(env, SET_HERE.load(Ordering::Relaxed))
}

fn blank_preference(mut env: HashMap<String, String>, set_here: bool) -> HashMap<String, String> {
    if set_here {
        env.entry(POWER_PREF_ENV.to_owned()).or_default();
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
    fn shells_get_a_blank_preference_only_when_dropshade_set_it() {
        let blanked = blank_preference(HashMap::new(), true);
        assert_eq!(blanked.get(POWER_PREF_ENV).map(String::as_str), Some(""));
        assert!(blank_preference(HashMap::new(), false).is_empty());
    }

    #[test]
    fn a_preference_in_terminal_env_reaches_the_shell() {
        let env = HashMap::from([(POWER_PREF_ENV.to_owned(), "high".to_owned())]);
        let kept = blank_preference(env, true);
        assert_eq!(kept[POWER_PREF_ENV], "high");
    }
}

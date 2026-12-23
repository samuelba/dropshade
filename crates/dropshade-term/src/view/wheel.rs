//! Turns wheel and touchpad movement into whole steps, carrying what is left over to the next
//! event. Touchpads and high-resolution wheels send movements far smaller than a step.

use iced::mouse::ScrollDelta;

/// What libinput and the compositors count as one wheel notch. Touchpads, and on layer-shell
/// surfaces also wheels that report fractions of a notch, move only in pixels.
const PIXELS_PER_NOTCH: f32 = 15.0;

/// How much larger than life the windowing layer reports movements, because of the display scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelScale {
    pub notches: f32,
    pub pixels: f32,
}

impl Default for WheelScale {
    fn default() -> Self {
        Self {
            notches: 1.0,
            pixels: 1.0,
        }
    }
}

impl WheelScale {
    pub(super) fn undo(self, delta: ScrollDelta) -> ScrollDelta {
        match delta {
            ScrollDelta::Lines { x, y } => ScrollDelta::Lines {
                x: x / self.notches,
                y: y / self.notches,
            },
            ScrollDelta::Pixels { x, y } => ScrollDelta::Pixels {
                x: x / self.pixels,
                y: y / self.pixels,
            },
        }
    }
}

/// The part of a step scrolled so far.
#[derive(Debug, Default)]
pub(super) struct WheelRemainder {
    per_notch: f32,
    part: f32,
    /// Whether the next movement in pixels repeats the notch before it: layershellev 0.19 passes
    /// on both forms in which Wayland sends a notch, where winit picks one.
    repeats: bool,
}

impl WheelRemainder {
    /// Adds a movement and takes out the whole steps, of which a wheel notch has `per_notch`.
    /// Another `per_notch` starts from zero; turning around does not, as fingers on a touchpad
    /// keep slipping back a little.
    pub fn advance(&mut self, per_notch: f32, delta: ScrollDelta) -> i32 {
        let (movement, in_pixels) = match delta {
            ScrollDelta::Lines { y, .. } => (y * per_notch, false),
            ScrollDelta::Pixels { y, .. } => (y * per_notch / PIXELS_PER_NOTCH, true),
        };
        if movement == 0.0 {
            return 0;
        }
        if in_pixels && self.repeats {
            self.repeats = false;
            return 0;
        }
        #[allow(clippy::float_cmp)]
        let continues = per_notch == self.per_notch;
        let total = if continues { self.part } else { 0.0 } + movement;
        let steps = total.trunc();
        *self = Self {
            per_notch,
            part: total - steps,
            repeats: !in_pixels,
        };
        #[allow(clippy::cast_possible_truncation)]
        let steps = steps as i32;
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole steps after each of these movements, in pixels.
    fn steps<const N: usize>(movements: [f32; N]) -> [i32; N] {
        let mut remainder = WheelRemainder::default();
        movements.map(|y| {
            let delta = ScrollDelta::Pixels { x: 0.0, y };
            remainder.advance(1.0, delta)
        })
    }

    #[test]
    fn small_movements_add_up_to_steps() {
        assert_eq!(steps([7.5, 3.75, 7.5, 26.25]), [0, 0, 1, 2]);
    }

    #[test]
    fn turning_around_keeps_the_remainder() {
        assert_eq!(steps([11.25, -3.75, 7.5]), [0, 0, 1]);
    }

    #[test]
    fn an_event_without_vertical_movement_keeps_the_remainder() {
        assert_eq!(steps([-11.25, -0.0, 0.0, -3.75]), [0, 0, 0, -1]);
    }

    #[test]
    fn pixels_after_a_notch_count_again_once_its_repeat_is_skipped() {
        let mut remainder = WheelRemainder::default();
        let notch = ScrollDelta::Lines { x: 0.0, y: 1.0 };
        let pixels = ScrollDelta::Pixels { x: 0.0, y: 15.0 };
        let steps = [notch, pixels, pixels].map(|delta| remainder.advance(1.0, delta));
        assert_eq!(steps, [1, 0, 1]);
    }
}

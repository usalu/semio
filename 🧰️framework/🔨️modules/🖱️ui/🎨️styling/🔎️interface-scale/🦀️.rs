//! 🔎️ The size of the whole interface as one device preference: allowed percent steps and the root font size they give.
//! It scales text and controls sized in `rem`; canvas content follows its own camera and must not read it. Twin of `🟦️.ts`.

/// 🪜️ The offered steps in percent, ascending.
pub const INTERFACE_SCALE_STEPS: [u32; 9] = [75, 80, 90, 100, 110, 125, 150, 175, 200];
/// ⚖️ The scale of a device that never chose one.
pub const INTERFACE_SCALE_DEFAULT: u32 = 100;
/// 🔤️ The root font size at 100 percent, in CSS pixels.
pub const ROOT_FONT_SIZE_PX: f64 = 16.0;

/// 🗜️ The allowed step nearest to `percent`, halves upwards; the default for a value that is not finite.
pub fn clamp_interface_scale(percent: f64) -> u32 {
    if !percent.is_finite() {
        return INTERFACE_SCALE_DEFAULT;
    }
    INTERFACE_SCALE_STEPS.into_iter().fold(INTERFACE_SCALE_STEPS[0], |best, step| if (f64::from(step) - percent).abs() <= (f64::from(best) - percent).abs() { step } else { best })
}

/// ➕️ The next larger step, or the largest.
pub fn next_interface_scale(percent: u32) -> u32 {
    INTERFACE_SCALE_STEPS.into_iter().find(|step| *step > percent).unwrap_or(INTERFACE_SCALE_STEPS[INTERFACE_SCALE_STEPS.len() - 1])
}

/// ➖️ The next smaller step, or the smallest.
pub fn previous_interface_scale(percent: u32) -> u32 {
    INTERFACE_SCALE_STEPS.into_iter().rev().find(|step| *step < percent).unwrap_or(INTERFACE_SCALE_STEPS[0])
}

/// 🌳️ The root font size in CSS pixels of the step `percent` stands for.
pub fn root_font_size(percent: f64) -> f64 {
    ROOT_FONT_SIZE_PX * f64::from(clamp_interface_scale(percent)) / 100.0
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

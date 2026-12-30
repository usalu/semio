//! 🧱️ Structural scene foundation: the scene schema and the diagram kit that every lowering builds on; re-exported by `semio-s-plugin-norm-structural-scene`.

extern crate semio_framework_value as value;
extern crate semio_framework_value_derive as value_derive;
extern crate semio_s_plugin_norm_compliance as norm;

#[path = "../🧬️schema/🦀️.rs"]
mod schema;
pub use schema::*;

#[path = "../📈️diagram-kit/🦀️.rs"]
pub mod diagram_kit;

/// 🎨️ The one tone of a utilisation ratio, decided by the shared [`norm::within_limit`] so the colour can never disagree with the check status: error beyond the limit, warning above 0.8, info otherwise.
pub fn utilisation_tone(ratio: f64) -> Tone {
    if !norm::within_limit(ratio) { Tone::Error } else if ratio > 0.8 { Tone::Warning } else { Tone::Info }
}

/// 🎨️ The tone of a part with its own `ratio` under a check of `status`: it never takes over the failure of another part, and it is no pass unless the check passes.
pub fn part_tone(status: norm::CheckStatus, ratio: f64) -> Tone {
    match utilisation_tone(ratio) {
        Tone::Info if status.severity() > norm::CheckStatus::Pass.severity() => Tone::Warning,
        tone => tone,
    }
}

/// 🎨️ The tone of a whole check follows its status alone: error when it fails, warning when it ranks above a pass, info otherwise. A ratio never turns a warning or an unverified check into a failure.
pub fn verdict_tone(status: norm::CheckStatus, _ratio: f64) -> Tone {
    match status {
        norm::CheckStatus::Fail => Tone::Error,
        status if status.severity() > norm::CheckStatus::Pass.severity() => Tone::Warning,
        _ => Tone::Info,
    }
}

/// 🎨️ The one scene status of a utilisation ratio, decided by the shared [`norm::within_limit`]: fail beyond the limit, warning above `near`, pass otherwise.
pub fn utilisation_status(ratio: f64, near: f64) -> CheckStatus {
    if !norm::within_limit(ratio) { CheckStatus::Fail } else if ratio > near { CheckStatus::Warning } else { CheckStatus::Pass }
}

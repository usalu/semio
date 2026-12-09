//! 🏁️ Which prepared browser components complete on their own.

/// 🧩️ Selects per-component completion for the authenticated Sourcing group or an independent singleton.
pub fn prepared_browser_completion_enabled(variant: &str, passes: usize, packages: usize, jobs: usize, dependencies: usize) -> bool {
    variant == "sourcing" || (passes == 1 && packages == 1 && jobs == 0 && dependencies == 0)
}

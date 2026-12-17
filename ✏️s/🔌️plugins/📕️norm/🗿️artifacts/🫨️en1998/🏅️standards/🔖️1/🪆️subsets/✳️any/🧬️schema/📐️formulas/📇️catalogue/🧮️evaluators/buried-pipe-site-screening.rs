//! 🗺️ Ground movement screening under EN 1998-4 §§6.3.4 and 6.5.1.

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Route {
    WavePassage,
    SiteAssessment,
    Unconfirmed,
}

/// 🌐️ Permits a wave-only route only for stable homogeneous soil and explicit exclusion of every screened hazard.
pub(super) fn select(ground: &str, hazards: [&str; 5]) -> Route {
    if ground == "unstable-or-heterogeneous" || hazards.contains(&"possible") {
        Route::SiteAssessment
    } else if ground == "stable" && hazards.into_iter().all(|finding| finding == "excluded") {
        Route::WavePassage
    } else {
        Route::Unconfirmed
    }
}

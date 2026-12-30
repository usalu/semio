//! 🌤️ DIN 4108-3 Annex A exposure and elevation applicability.

/// 🌤️ Exterior component exposure for the Annex A evaporation-period saturation pressure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnnexADryingExposure {
    WallOrAtticCeiling,
    ShadedOrLightRoof,
    UnshadedDarkRoof,
}

impl AnnexADryingExposure {
    pub fn pressure_pa(self) -> f64 {
        semio_s_plugin_norm_compliance::ndp_common(match self {
            Self::WallOrAtticCeiling | Self::ShadedOrLightRoof => "ndp.din4108-3.annex-a.drying-pressure.1700",
            Self::UnshadedDarkRoof => "ndp.din4108-3.annex-a.drying-pressure.2000",
        })
    }
}

/// 🗺️ The elevation exclusion in DIN 4108-3:2024-03 §5.2.1.
pub fn annex_a_elevation_in_scope(elevation_m: f64) -> Option<bool> {
    elevation_m.is_finite().then(|| elevation_m <= semio_s_plugin_norm_compliance::ndp_common("ndp.din4108-3.annex-a.elevation-max"))
}

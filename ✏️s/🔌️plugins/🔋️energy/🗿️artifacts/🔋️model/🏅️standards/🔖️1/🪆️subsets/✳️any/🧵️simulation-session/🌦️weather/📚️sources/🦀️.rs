//! 📚️ The weather a run can name. Every choice is the document's one `weatherLink`: an EPW artifact of the space, or one of the built-in
//! choices under a reserved artifact id. A document without a link names no weather and is refused, so no run is silently synthetic.

use crate::kernel::SimulationEnvironment;
use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText;
use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
use semio_os_kernel::pack::snapshot::ArtifactPack;
use semio_s_plugin_energy_epw::WeatherSummary;
use semio_ui_locale::LocalizedLabel;

/// 🔗️ The link role the document's weather slot declares.
const WEATHER_ROLE: &str = "weather";
/// 🏔️ Denver International Airport TMY3, the climate of the ANSI/ASHRAE 140 case family.
const DENVER_TMY3_EPW: &str = include_str!("../../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");

/// 🌦️ Where a run's outdoor conditions come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnergyWeatherSource {
    Linked,
    DenverTmy3,
    SyntheticTestClimate,
    HeatingDesignDay,
    CoolingDesignDay,
}

impl EnergyWeatherSource {
    pub const BUILT_IN: [Self; 4] = [Self::DenverTmy3, Self::SyntheticTestClimate, Self::HeatingDesignDay, Self::CoolingDesignDay];

    /// 🔖️ The reserved artifact id of a built-in choice; a linked artifact has none.
    pub fn artifact_id(self) -> Option<&'static str> {
        match self {
            Self::Linked => None,
            Self::DenverTmy3 => Some("energy-weather-denver-tmy3"),
            Self::SyntheticTestClimate => Some("energy-weather-synthetic-test-climate"),
            Self::HeatingDesignDay => Some("energy-weather-heating-design-day"),
            Self::CoolingDesignDay => Some("energy-weather-cooling-design-day"),
        }
    }

    pub fn of(link: &store::ArtifactLink) -> Self {
        Self::BUILT_IN.into_iter().find(|source| source.artifact_id() == Some(link.target.artifact_id.as_str())).unwrap_or(Self::Linked)
    }

    /// 🔗️ The weather link that selects a built-in choice.
    pub fn link(self) -> Option<store::ArtifactLink> {
        let target = ArtifactRef { artifact_id: self.artifact_id()?.to_string(), dialect: ArtifactDialect { artifact_kind: "s.stdio.epw".into(), standard: "energyplus".into(), subset: "*".into() } };
        Some(store::ArtifactLink { target, pin: store::LinkPin::Head, role: WEATHER_ROLE.into() })
    }

    pub fn uri(self) -> Option<String> {
        self.link().map(|link| link.target.to_uri())
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::Linked => LocalizedLabel::native("Linked EPW artifact", "Verknüpftes EPW-Artefakt"),
            Self::DenverTmy3 => LocalizedLabel::native("Denver TMY3 (built in)", "Denver TMY3 (mitgeliefert)"),
            Self::SyntheticTestClimate => LocalizedLabel::native("Synthetic test climate (not real weather)", "Synthetisches Testklima (kein echtes Wetter)"),
            Self::HeatingDesignDay => LocalizedLabel::native("Heating design condition: constant -10 °C, no sun", "Heizauslegung: konstant -10 °C, ohne Sonne"),
            Self::CoolingDesignDay => LocalizedLabel::native("Cooling design condition: constant 35 °C, sun 08-17 h", "Kühlauslegung: konstant 35 °C, Sonne 08-17 Uhr"),
        }
    }

    /// ⚙️ The engine environment a run of this source uses; only the design conditions leave the weather run period.
    pub fn environment(self) -> SimulationEnvironment {
        match self {
            Self::HeatingDesignDay => SimulationEnvironment::HeatingDesignDay,
            Self::CoolingDesignDay => SimulationEnvironment::CoolingDesignDay,
            Self::Linked | Self::DenverTmy3 | Self::SyntheticTestClimate => SimulationEnvironment::WeatherRunPeriod,
        }
    }
}

/// 📦️ The built-in Denver file as the same canonical snapshot pack a linked EPW artifact answers with.
pub(crate) fn denver_pack() -> Result<Vec<u8>, String> {
    static PACK: std::sync::LazyLock<Result<Vec<u8>, String>> = std::sync::LazyLock::new(|| semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::io::decode_epw(DENVER_TMY3_EPW).map(|snapshot| snapshot.encode_pack()).map_err(|error| error.to_string()));
    PACK.clone()
}

/// 📈️ The preview of the built-in Denver file, computed once.
pub fn denver_summary() -> Option<&'static WeatherSummary> {
    static SUMMARY: std::sync::LazyLock<Option<WeatherSummary>> = std::sync::LazyLock::new(|| semio_s_plugin_energy_epw::parse(DENVER_TMY3_EPW).ok().and_then(|weather| semio_s_plugin_energy_epw::summarize(&weather)));
    SUMMARY.as_ref()
}

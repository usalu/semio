//! 🧬️ Original Energy document fields retain immutable metadata and path-local model authority.
use super::state::EnergyModelState;
use semio_framework_value::shared_issuance::SealedShared;

/// 🔋️ Native Energy document authority contains the sole persistent model and its original composition headers.
#[derive(Clone,Debug,PartialEq,semio_framework_value::ToValue,semio_framework_value::NativeReceive,semio_framework_value::RetireOwned,semio_framework_value::SnapshotProjection,semio_framework_value::CanonicalJsonTree,framework_schema::ArtifactSchema)]
#[artifact_schema(id="s.energy.model")]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all="camelCase",by_value_projection)]
pub struct EnergyModelSnapshot{
    #[state(artifact)]
    pub schema:SealedShared<String>,
    #[state(artifact)]
    pub model:EnergyModelState,
    #[state(artifact)]
    #[link_slot(roles("model"))]
    pub referenced_model:SealedShared<Option<store::ArtifactLink>>,
    #[state(artifact)]
    #[link_slot(roles("weather"))]
    pub weather_link:SealedShared<Option<store::ArtifactLink>>,
    #[state(artifact)]
    pub portable_weather:SealedShared<Option<crate::portable_weather::PortableWeather>>,
}

impl EnergyModelSnapshot {
    /// 🌧️ Returns a capture only when it names the currently selected pinned weather source.
    pub fn selected_portable_weather(&self) -> Option<&crate::portable_weather::PortableWeather> {
        self.portable_weather.get().as_ref().filter(|capture| capture.selected_by(self.weather_link.get().as_ref()))
    }
}

#[path="🌱️genesis/🦀️.rs"]pub mod genesis;

#[path="📦️pack/🦀️.rs"]pub mod pack;


#[path="📜️carrier/🦀️.rs"]mod carrier;

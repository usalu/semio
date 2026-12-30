//! 🌧️ One authored weather change retains the selected link and its independently pinned capture.
use crate::{diff::ReferenceEnergyModelDiff, snapshot::{portable_weather::PortableWeather, reference::EnergyModelSnapshot}};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

/// 🌦️ Replaces both weather authorities in a single reversible document mutation.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[dsl(keyword = "set-portable-weather")]
#[value(rename_all = "camelCase")]
pub struct SetPortableWeather {
    pub weather_link: Option<protocol::ArtifactLink>,
    pub portable_weather: Option<PortableWeather>,
}

impl SetPortableWeather {
    /// 📌 Accepts complete weather identities, including an independently retained older capture.
    pub fn valid(&self) -> bool {
        self.weather_link.as_ref().is_none_or(::semio_s_artifact_energy_model_native_mutations_single::root::valid_link)
            && self.portable_weather.as_ref().is_none_or(PortableWeather::is_capture_eligible)
    }

    fn valid_base(base: &EnergyModelSnapshot) -> bool {
        base.weather_link.as_ref().is_none_or(::semio_s_artifact_energy_model_native_mutations_single::root::valid_link)
            && base.portable_weather.as_ref().is_none_or(PortableWeather::is_capture_eligible)
    }

}

#[path = "🔺️diff/🦀️.rs"]
mod diff;
#[path = "↩️inverse/🦀️.rs"]
mod inverse;

impl<Op> protocol::MutationKind<EnergyModelSnapshot, Op> for SetPortableWeather
where Op: protocol::Mutation<EnergyModelSnapshot, Diff = ReferenceEnergyModelDiff> + From<SetPortableWeather> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "portable-weather", kind: "set-portable-weather", record: "SetPortableWeather" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set portable weather", "Portables Wetter setzen") }
}

impl<Op> protocol::ColdMutationKind<EnergyModelSnapshot, Op> for SetPortableWeather
where Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = ReferenceEnergyModelDiff> + From<SetPortableWeather> {
    fn diff(&self, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<ReferenceEnergyModelDiff> { self.reference_diff(base) }
    fn inverse(&self, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { Ok(self.reference_inverse(base).map(Into::into).into_iter().collect()) }
}

#[path = "🧳️native/🦀️.rs"]
mod native;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

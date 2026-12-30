//! 🧬️ EnergyModel diff schema — a sparse, typed, per-entity delta over the snapshot. [`ReferenceEnergyModelDiff::model`] mirrors
//! [`crate::model::Model`] field for field with [`ModelPatch`]: every collection is keyed rows (removed, inserted,
//! modified), every record a field patch. Only the central applier turns a diff into a snapshot.

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_s_plugin_energy_engine_air_exchange as air_exchange;
extern crate semio_s_plugin_energy_engine_calendar as calendar;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_schedule as schedule;
extern crate semio_s_artifact_energy_model_diff_patch as diff_patch;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

use crate::diff_patch::{FieldPatch, Unchanged};
use crate::snapshot::reference::EnergyModelSnapshot;
use framework_schema::ArtifactSchema;
use protocol::{ApplyCapability, DiffAlgebra, ColdDiffAlgebra, MutationApplyResult, MutationDiff, ColdMutationDiff};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

#[path = "🧱️entities/🦀️.rs"]
pub mod entities;

pub use entities::*;

#[path = "🌉️native-cold/🦀️.rs"]
mod native_cold;

//#region 🔖️LinkSlotDelta
/// 🔗️ A link slot's delta. The field is `Option<EnergyLinkSlotDelta>`, and ABSENT means the slot did
/// not change at all — a typed three-state instead of the `Option<Option<ArtifactLink>>` double
/// option, whose JSON form collapsed "unchanged" and "now detached" onto the same `null` and made a
/// detach undecodable (ticket 26/09/06/ENERGY-PLUGIN-END-TO-END).
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum EnergyLinkSlotDelta {
    Detached,
    Attached { link: store::ArtifactLink },
}

impl EnergyLinkSlotDelta {
    /// 🌀️ The delta that leaves a slot holding `link`.
    pub fn leaving(link: &Option<store::ArtifactLink>) -> Self {
        link.as_ref().map_or(Self::Detached, |link| Self::Attached { link: link.clone() })
    }

    fn link(&self) -> Option<store::ArtifactLink> {
        match self {
            Self::Detached => None,
            Self::Attached { link } => Some(link.clone()),
        }
    }
}
//#endregion 🔖️LinkSlotDelta

/// 🌧️ A portable weather replacement distinguishes clearing the field from leaving it unchanged.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum PortableWeatherDelta {
    Detached,
    Attached { capture: snapshot::portable_weather::PortableWeather },
}

impl PortableWeatherDelta {
    /// 🌦️ The delta that restores the complete prior capture, including its own pinned link.
    pub fn leaving(capture: &Option<snapshot::portable_weather::PortableWeather>) -> Self {
        capture.as_ref().map_or(Self::Detached, |capture| Self::Attached { capture: capture.clone() })
    }
    fn capture(&self) -> Option<snapshot::portable_weather::PortableWeather> {
        match self { Self::Detached => None, Self::Attached { capture } => Some(capture.clone()) }
    }
}

//#region 🔖️Diff
/// 🔺️ Sparse delta for the energy-model artifact: the model patch plus the two link slots. Absent means unchanged.
#[derive(Clone, Debug, Default, PartialEq, ArtifactSchema, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
#[artifact_schema(id = "s.energy.model")]
#[value(rename_all = "camelCase")]
pub struct ReferenceEnergyModelDiff {
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Unchanged::unchanged")]
    pub model: ModelPatch,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub referenced_model: Option<EnergyLinkSlotDelta>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub weather_link: Option<EnergyLinkSlotDelta>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub portable_weather: Option<PortableWeatherDelta>,
}

impl ReferenceEnergyModelDiff {
    /// 🩹 The diff that carries exactly `model`.
    pub fn of(model: ModelPatch) -> Self {
        Self { model, ..Self::default() }
    }

    /// 🌦️ The diff that attaches or detaches the weather file slot.
    pub fn weather(delta: EnergyLinkSlotDelta) -> Self {
        Self { weather_link: Some(delta), ..Self::default() }
    }

    /// 🌧️ Atomically replaces the weather selection and its separately pinned portable capture.
    pub fn portable_weather(weather_link: Option<store::ArtifactLink>, portable_weather: Option<snapshot::portable_weather::PortableWeather>) -> Self {
        let weather_link = match weather_link { Some(link) => EnergyLinkSlotDelta::Attached { link }, None => EnergyLinkSlotDelta::Detached };
        let portable_weather = match portable_weather { Some(capture) => PortableWeatherDelta::Attached { capture }, None => PortableWeatherDelta::Detached };
        Self { weather_link: Some(weather_link), portable_weather: Some(portable_weather), ..Self::default() }
    }

    /// 🪢️ The diff that attaches or detaches the referenced-model slot.
    pub fn referenced(delta: EnergyLinkSlotDelta) -> Self {
        Self { referenced_model: Some(delta), ..Self::default() }
    }
}

impl MutationDiff<EnergyModelSnapshot> for ReferenceEnergyModelDiff {



}

impl ColdMutationDiff<EnergyModelSnapshot> for ReferenceEnergyModelDiff {
    fn absorb(&mut self, other: Self) {
        self.model.absorb(other.model);
        if other.referenced_model.is_some() {
            self.referenced_model = other.referenced_model;
        }
        if other.weather_link.is_some() {
            self.weather_link = other.weather_link;
        }
        if other.portable_weather.is_some() {
            self.portable_weather = other.portable_weather;
        }
    }

    fn apply(&self, base: &mut EnergyModelSnapshot, _capability: ApplyCapability) -> MutationApplyResult<()> {
        if <Self as protocol::DiffAlgebra<EnergyModelSnapshot>>::is_empty(self) { return Ok(()); }
        let install_model = self.model.prepare_fields(&base.model, _capability)?;
        let referenced = self.referenced_model.as_ref().map(|delta| protocol::PreparedField::new(delta.link(), semio_framework_value::FromValue::retire_decoded, _capability));
        let weather = self.weather_link.as_ref().map(|delta| protocol::PreparedField::new(delta.link(), semio_framework_value::FromValue::retire_decoded, _capability));
        let portable = self.portable_weather.as_ref().map(|delta| protocol::PreparedField::new(delta.capture(), semio_framework_value::FromValue::retire_decoded, _capability));
        install_model(&mut base.model);
        if let Some(prepared) = referenced { prepared.install(&mut base.referenced_model); }
        if let Some(prepared) = weather { prepared.install(&mut base.weather_link); }
        if let Some(prepared) = portable { prepared.install(&mut base.portable_weather); }
        Ok(())
    }
}

impl DiffAlgebra<EnergyModelSnapshot> for ReferenceEnergyModelDiff {


    fn is_empty(&self) -> bool {
        self.model.unchanged() && self.referenced_model.is_none() && self.weather_link.is_none() && self.portable_weather.is_none()
    }
}

impl ColdDiffAlgebra<EnergyModelSnapshot> for ReferenceEnergyModelDiff {
    fn inverse(&self, base: &EnergyModelSnapshot) -> Self {
        Self {
            model: self.model.inverse(&base.model),
            referenced_model: self.referenced_model.as_ref().map(|_| EnergyLinkSlotDelta::leaving(&base.referenced_model)),
            weather_link: self.weather_link.as_ref().map(|_| EnergyLinkSlotDelta::leaving(&base.weather_link)),
            portable_weather: self.portable_weather.as_ref().map(|_| PortableWeatherDelta::leaving(&base.portable_weather)),
        }
    }
}
//#endregion 🔖️Diff

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#region 🧬️Facet
/// 🔀️ The diff facet's five handcrafted language leaves, owned here beside the diff they describe; the artifact schema
/// descriptor (`semio_s_artifact_energy_model_schema`) assembles them.
pub const FACET: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves {
    rust: include_str!("🦀️.rs"),
    typescript: include_str!("🟦️.ts"),
    graphql: include_str!("🔗️.graphql"),
    json_schema: include_str!("🔣️.json"),
    proto: include_str!("🛰️.proto"),
};
//#endregion 🧬️Facet

//#region 🚪️Representations
#[path = "../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
pub mod text;
#[path = "../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
pub mod binary;
//#endregion 🚪️Representations

use snapshot::{original as native_snapshot,state as native_state};
#[path="🧬️original/🦀️.rs"]pub mod original;

pub use original::EnergyModelDiff;

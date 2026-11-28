//! 🧱️ EN 1991 diff rows (accidental): the sparse field patch, key extractor and keyed row delta of 9 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `AccidentalCase` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccidentalCaseKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::AccidentalCase> for AccidentalCaseKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::AccidentalCase) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `ImpactAction` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactActionKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::ImpactAction> for ImpactActionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::ImpactAction) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `InternalExplosion` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InternalExplosionKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::InternalExplosion> for InternalExplosionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::InternalExplosion) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `HelicopterLanding` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HelicopterLandingKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::HelicopterLanding> for HelicopterLandingKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::HelicopterLanding) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `TieRun` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TieRunKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::TieRun> for TieRunKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::TieRun) -> String {
        row.id.clone()
    }
}

/// 🔑️ Key extractor of the foreign `FallingLoad` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallingLoadKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::FallingLoad> for FallingLoadKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::FallingLoad) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `AccidentalCase`.
    pub En1991AccidentalCasePatch of semio_s_artifact_norm_en1991_model::AccidentalCase { set { impact: Vec<semio_s_artifact_norm_en1991_model::AccidentalImpact>, explosion: Vec<semio_s_artifact_norm_en1991_model::AccidentalExplosion> } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `AccidentalCase` list.
    pub En1991AccidentalCaseDelta { removal: En1991AccidentalCaseRemoval, insertion: En1991AccidentalCaseInsertion, relocation: En1991AccidentalCaseRelocation, modification: En1991AccidentalCaseModification, row: semio_s_artifact_norm_en1991_model::AccidentalCase, patch: En1991AccidentalCasePatch, list: Vec<semio_s_artifact_norm_en1991_model::AccidentalCase>, key: String = by AccidentalCaseKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `ImpactAction`.
    pub En1991ImpactActionPatch of semio_s_artifact_norm_en1991_model::ImpactAction { set { kind: u8, mass: f64, speed: f64, stiffness: f64, height: f64, x: f64, y: f64, assumed_force: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `ImpactAction` list.
    pub En1991ImpactActionDelta { removal: En1991ImpactActionRemoval, insertion: En1991ImpactActionInsertion, relocation: En1991ImpactActionRelocation, modification: En1991ImpactActionModification, row: semio_s_artifact_norm_en1991_model::ImpactAction, patch: En1991ImpactActionPatch, list: Vec<semio_s_artifact_norm_en1991_model::ImpactAction>, key: String = by ImpactActionKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `InternalExplosion`.
    pub En1991InternalExplosionPatch of semio_s_artifact_norm_en1991_model::InternalExplosion { set { volume: f64, vent_area: f64, vent_pressure: f64, assumed_pressure: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `InternalExplosion` list.
    pub En1991InternalExplosionDelta { removal: En1991InternalExplosionRemoval, insertion: En1991InternalExplosionInsertion, relocation: En1991InternalExplosionRelocation, modification: En1991InternalExplosionModification, row: semio_s_artifact_norm_en1991_model::InternalExplosion, patch: En1991InternalExplosionPatch, list: Vec<semio_s_artifact_norm_en1991_model::InternalExplosion>, key: String = by InternalExplosionKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `HelicopterLanding`.
    pub En1991HelicopterLandingPatch of semio_s_artifact_norm_en1991_model::HelicopterLanding { set { mass: f64, x: f64, y: f64, height: f64, assumed_force: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `HelicopterLanding` list.
    pub En1991HelicopterLandingDelta { removal: En1991HelicopterLandingRemoval, insertion: En1991HelicopterLandingInsertion, relocation: En1991HelicopterLandingRelocation, modification: En1991HelicopterLandingModification, row: semio_s_artifact_norm_en1991_model::HelicopterLanding, patch: En1991HelicopterLandingPatch, list: Vec<semio_s_artifact_norm_en1991_model::HelicopterLanding>, key: String = by HelicopterLandingKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `TieRun`.
    pub En1991TieRunPatch of semio_s_artifact_norm_en1991_model::TieRun { set { kind: u8, spacing: f64, span: f64, dead_load: f64, imposed_load: f64, psi: f64, x: f64, y: f64, provided_force: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `TieRun` list.
    pub En1991TieRunDelta { removal: En1991TieRunRemoval, insertion: En1991TieRunInsertion, relocation: En1991TieRunRelocation, modification: En1991TieRunModification, row: semio_s_artifact_norm_en1991_model::TieRun, patch: En1991TieRunPatch, list: Vec<semio_s_artifact_norm_en1991_model::TieRun>, key: String = by TieRunKey }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `FallingLoad`.
    pub En1991FallingLoadPatch of semio_s_artifact_norm_en1991_model::FallingLoad { set { mass: f64, drop_height: f64, stopping_distance: f64, x: f64, y: f64, assumed_force: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `FallingLoad` list.
    pub En1991FallingLoadDelta { removal: En1991FallingLoadRemoval, insertion: En1991FallingLoadInsertion, relocation: En1991FallingLoadRelocation, modification: En1991FallingLoadModification, row: semio_s_artifact_norm_en1991_model::FallingLoad, patch: En1991FallingLoadPatch, list: Vec<semio_s_artifact_norm_en1991_model::FallingLoad>, key: String = by FallingLoadKey }
}

/// 🔑️ Key extractor of the foreign `DustExplosion` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DustExplosionKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::DustExplosion> for DustExplosionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::DustExplosion) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `DustExplosion`.
    pub En1991DustExplosionPatch of semio_s_artifact_norm_en1991_model::DustExplosion { set { kst: f64, p_max: f64, volume: f64, vent_area: f64, static_opening_pressure: f64, design_pressure: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `DustExplosion` list.
    pub En1991DustExplosionDelta { removal: En1991DustExplosionRemoval, insertion: En1991DustExplosionInsertion, relocation: En1991DustExplosionRelocation, modification: En1991DustExplosionModification, row: semio_s_artifact_norm_en1991_model::DustExplosion, patch: En1991DustExplosionPatch, list: Vec<semio_s_artifact_norm_en1991_model::DustExplosion>, key: String = by DustExplosionKey }
}

/// 🔑️ Key extractor of the foreign `SupportCollision` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SupportCollisionKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::SupportCollision> for SupportCollisionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::SupportCollision) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `SupportCollision`.
    pub En1991SupportCollisionPatch of semio_s_artifact_norm_en1991_model::SupportCollision { set { location: String, assumed_force_x: f64, assumed_force_y: f64, height: f64, position_x: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `SupportCollision` list.
    pub En1991SupportCollisionDelta { removal: En1991SupportCollisionRemoval, insertion: En1991SupportCollisionInsertion, relocation: En1991SupportCollisionRelocation, modification: En1991SupportCollisionModification, row: semio_s_artifact_norm_en1991_model::SupportCollision, patch: En1991SupportCollisionPatch, list: Vec<semio_s_artifact_norm_en1991_model::SupportCollision>, key: String = by SupportCollisionKey }
}

/// 🔑️ Key extractor of the foreign `LocalFire` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalFireKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1991_model::LocalFire> for LocalFireKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1991_model::LocalFire) -> String {
        row.id.clone()
    }
}

protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `LocalFire`.
    pub En1991LocalFirePatch of semio_s_artifact_norm_en1991_model::LocalFire { set { fire_diameter: f64, heat_release_rate: f64, ceiling_height: f64, horizontal_distance: f64, assumed_flux: f64 } }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of one `LocalFire` list.
    pub En1991LocalFireDelta { removal: En1991LocalFireRemoval, insertion: En1991LocalFireInsertion, relocation: En1991LocalFireRelocation, modification: En1991LocalFireModification, row: semio_s_artifact_norm_en1991_model::LocalFire, patch: En1991LocalFirePatch, list: Vec<semio_s_artifact_norm_en1991_model::LocalFire>, key: String = by LocalFireKey }
}

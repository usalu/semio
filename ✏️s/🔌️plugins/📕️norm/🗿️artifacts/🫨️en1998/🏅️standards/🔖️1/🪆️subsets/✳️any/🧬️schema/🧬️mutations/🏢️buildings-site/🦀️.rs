//! 🏢️ EN 1998 buildings mutation leaves: site, and the statements about its zeros.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-site-s-ap-r/🦀️.rs"]
pub mod change_site_s_ap_r;
#[path = "../✏️change-site-a-gr/🦀️.rs"]
pub mod change_site_a_gr;
#[path = "../✏️change-site-de-ground-combo/🦀️.rs"]
pub mod change_site_de_ground_combo;
#[path = "../✏️change-site-en-ground-type/🦀️.rs"]
pub mod change_site_en_ground_type;
#[path = "../✏️change-site-en-spectrum-type/🦀️.rs"]
pub mod change_site_en_spectrum_type;
#[path = "../✏️change-site-importance-class/🦀️.rs"]
pub mod change_site_importance_class;
#[path = "../0️⃣️change-stated-zero/🦀️.rs"]
pub mod change_stated_zero;
#[path = "../🕳️remove-stated-zero/🦀️.rs"]
pub mod remove_stated_zero;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the site mutation leaves and the statements about zeros.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BuildingsSiteMutation {
    ChangeSiteSApR(change_site_s_ap_r::ChangeSiteSApR),
    ChangeSiteAGr(change_site_a_gr::ChangeSiteAGr),
    ChangeSiteDeGroundCombo(change_site_de_ground_combo::ChangeSiteDeGroundCombo),
    ChangeSiteEnGroundType(change_site_en_ground_type::ChangeSiteEnGroundType),
    ChangeSiteEnSpectrumType(change_site_en_spectrum_type::ChangeSiteEnSpectrumType),
    ChangeSiteImportanceClass(change_site_importance_class::ChangeSiteImportanceClass),
    ChangeStatedZero(change_stated_zero::ChangeStatedZero),
    RemoveStatedZero(remove_stated_zero::RemoveStatedZero),
}

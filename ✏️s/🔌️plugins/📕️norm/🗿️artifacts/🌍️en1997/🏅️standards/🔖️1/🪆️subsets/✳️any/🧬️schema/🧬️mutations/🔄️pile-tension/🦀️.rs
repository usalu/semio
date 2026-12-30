//! 🔄️ EN 1997 pile mutation leaves: tension permanent, tension of a variable action.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔄️change-pile-tension-permanent/🦀️.rs"]
pub mod change_pile_tension_permanent;
#[path = "../🔄️change-pile-action-tension/🦀️.rs"]
pub mod change_pile_action_tension;
#[path = "../🔄️change-pile-drop-height/🦀️.rs"]
pub mod change_pile_drop_height;
#[path = "../🔄️change-pile-set-per-blow/🦀️.rs"]
pub mod change_pile_set_per_blow;
#[path = "../🔄️change-pile-elastic-compression/🦀️.rs"]
pub mod change_pile_elastic_compression;
#[path = "../🔄️change-pile-hammer-efficiency/🦀️.rs"]
pub mod change_pile_hammer_efficiency;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🔄️pile-tension` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum PileTensionMutation {
    ChangePileTensionPermanent(change_pile_tension_permanent::ChangePileTensionPermanent),
    ChangePileActionTension(change_pile_action_tension::ChangePileActionTension),
    ChangePileDropHeight(change_pile_drop_height::ChangePileDropHeight),
    ChangePileSetPerBlow(change_pile_set_per_blow::ChangePileSetPerBlow),
    ChangePileElasticCompression(change_pile_elastic_compression::ChangePileElasticCompression),
    ChangePileHammerEfficiency(change_pile_hammer_efficiency::ChangePileHammerEfficiency),
}
//#endregion 🔖️Group

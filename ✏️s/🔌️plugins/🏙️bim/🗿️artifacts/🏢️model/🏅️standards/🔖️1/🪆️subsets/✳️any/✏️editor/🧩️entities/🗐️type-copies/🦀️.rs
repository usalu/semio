//! 🗐️ The `create-*-type` mutation that brings a copy of one library type: every authored value of the original under a new id and name.

use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

/// 🗐️ The mutation creating `copy` from the type `id`, named by the first `name(original, attempt)` no type of the same family holds; none when `id` is not a type.
pub fn type_copy(snapshot: &ModelSnapshot, id: &str, copy: &str, name: impl Fn(&str, usize) -> String) -> Option<ModelMutation> {
    macro_rules! copy {
        ($types:ident, $variant:ident, $leaf:ty, $record:ident) => {
            if let Some(original) = snapshot.$types.get(id) {
                let mut record = original.clone();
                record.name = (0..).map(|attempt| name(&original.name, attempt)).find(|candidate| snapshot.$types.values().all(|other| other.name != *candidate))?;
                type Leaf = $leaf;
                return Some(ModelMutation::$variant(Leaf { id: copy.into(), $record: record }));
            }
        };
    }
    copy!(wall_types, CreateWallType, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::create_wall_type::CreateWallType, wall_type);
    copy!(slab_types, CreateSlabType, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::create_slab_type::CreateSlabType, slab_type);
    copy!(ceiling_types, CreateCeilingType, semio_s_artifact_bim_model_mut_any_89::standards::v1::subsets::any::schema::mutations::create_ceiling_type::CreateCeilingType, ceiling_type);
    copy!(roof_types, CreateRoofType, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::create_roof_type::CreateRoofType, roof_type);
    copy!(column_types, CreateColumnType, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::create_column_type::CreateColumnType, column_type);
    copy!(beam_types, CreateBeamType, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::create_beam_type::CreateBeamType, beam_type);
    copy!(curtain_wall_types, CreateCurtainWallType, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::create_curtain_wall_type::CreateCurtainWallType, curtain_wall_type);
    copy!(window_types, CreateWindowType, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::create_window_type::CreateWindowType, window_type);
    copy!(door_types, CreateDoorType, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::create_door_type::CreateDoorType, door_type);
    None
}

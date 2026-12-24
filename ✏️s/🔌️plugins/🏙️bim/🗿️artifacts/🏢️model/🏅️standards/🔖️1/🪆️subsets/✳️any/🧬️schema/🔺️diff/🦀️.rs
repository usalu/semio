//! 🔺️ BIM model diff: a sparse per-collection keyed delta (`Created | Deleted | Replaced | Patched` per id) plus a
//! project patch. The central applier is the only caller of [`ColdMutationDiff::apply`].

use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::entities::*;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::*;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{StructuralSupport, LoadCase, StructuralLoad, StructuralLocation, Restraints};
use protocol::{ApplyCapability, ColdDiffAlgebra, ColdMutationDiff, DiffAlgebra, DiffRegions, MutationApplyResult, MutationDiff, TouchedPaths};
use schema::ArtifactSchema;

#[path = "🩹️patches/🦀️.rs"]
pub mod patches;

use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::{PropertySetPatch, ClassificationSetPatch, KeyedDelta, combine_patch, combine, Patch, non_empty, Entry};
pub use patches::*;
use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::diff::patches::hand_written::{OptionGroupPatch, DesignOptionPatch, WorksetPatch, ElementMembershipPatch, GroupPatch, StructuralSupportPatch, LoadCasePatch, StructuralLoadPatch};
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::library::{MaterialPatch, WallTypePatch, SlabTypePatch, RoofTypePatch, ColumnTypePatch, BeamTypePatch, WindowTypePatch, DoorTypePatch, CurtainWallTypePatch, CeilingTypePatch, SpaceConditionsPatch, FamilyPatch, FamilyParameterPatch, FamilySolidPatch, ComponentPatch, ComponentOverridePatch, MepElementPatch, PropertyTemplatePatch, ClassificationSystemPatch};
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::site_and_spaces::{SitePatch, BuildingPatch, StoreyPatch, GridLinePatch, SpacePatch, ZonePatch, AreaSchemePatch, WallSweepPatch, ProjectPatch};
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::walls_and_curtain_walls::{WallPatch, CurtainWallPatch, CurtainPanelOverridePatch};
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::columns_beams_slabs::{ColumnPatch, BeamPatch, SlabPatch};
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::ceilings_roofs_openings::{RoofPatch, OpeningPatch, CeilingPatch};
use semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::diff::patches::building_elements::stairs_railings_ramps::{StairPatch, RailingPatch, RampPatch};
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::documentation::{ViewPatch, SheetPatch, ViewportPatch, SheetRevisionPatch, DimensionPatch, TagPatch, TextNotePatch, LeaderPatch, AnnotationStylePatch, SchedulePatch};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::patches::coordination::{ClashSetPatch, RulePatch, IssuePatch, IssueCommentPatch};

//#region 🔖️ModelDiff
macro_rules! collections {
    ($callback:ident) => {
        $callback! {
            option_groups: OptionGroup, OptionGroupPatch;
            design_options: DesignOption, DesignOptionPatch;
            worksets: Workset, WorksetPatch;
            element_options: ElementMembership, ElementMembershipPatch;
            element_worksets: ElementMembership, ElementMembershipPatch;
            supports: StructuralSupport, StructuralSupportPatch;
            load_cases: LoadCase, LoadCasePatch;
            loads: StructuralLoad, StructuralLoadPatch;
            materials: Material, MaterialPatch;
            wall_types: WallType, WallTypePatch;
            slab_types: SlabType, SlabTypePatch;
            roof_types: RoofType, RoofTypePatch;
            column_types: ColumnType, ColumnTypePatch;
            beam_types: BeamType, BeamTypePatch;
            window_types: WindowType, WindowTypePatch;
            door_types: DoorType, DoorTypePatch;
            curtain_wall_types: CurtainWallType, CurtainWallTypePatch;
            sites: Site, SitePatch;
            buildings: Building, BuildingPatch;
            storeys: Storey, StoreyPatch;
            grids: GridLine, GridLinePatch;
            walls: Wall, WallPatch;
            curtain_walls: CurtainWall, CurtainWallPatch;
            curtain_panel_overrides: CurtainPanelOverride, CurtainPanelOverridePatch;
            columns: Column, ColumnPatch;
            beams: Beam, BeamPatch;
            slabs: Slab, SlabPatch;
            roofs: Roof, RoofPatch;
            openings: Opening, OpeningPatch;
            stairs: Stair, StairPatch;
            railings: Railing, RailingPatch;
            ramps: Ramp, RampPatch;
            ceiling_types: CeilingType, CeilingTypePatch;
            ceilings: Ceiling, CeilingPatch;
            spaces: Space, SpacePatch;
            zones: Zone, ZonePatch;
            area_schemes: AreaScheme, AreaSchemePatch;
            space_conditions: SpaceConditions, SpaceConditionsPatch;
            views: View, ViewPatch;
            sheets: Sheet, SheetPatch;
            viewports: Viewport, ViewportPatch;
            sheet_revisions: SheetRevision, SheetRevisionPatch;
            clash_sets: ClashSet, ClashSetPatch;
            rules: Rule, RulePatch;
            issues: Issue, IssuePatch;
            issue_comments: IssueComment, IssueCommentPatch;
            dimensions: Dimension, DimensionPatch;
            tags: Tag, TagPatch;
            text_notes: TextNote, TextNotePatch;
            leaders: Leader, LeaderPatch;
            annotation_styles: AnnotationStyle, AnnotationStylePatch;
            wall_sweeps: WallSweep, WallSweepPatch;
            schedules: Schedule, SchedulePatch;
            families: Family, FamilyPatch;
            family_parameters: FamilyParameter, FamilyParameterPatch;
            family_solids: FamilySolid, FamilySolidPatch;
            components: Component, ComponentPatch;
            component_overrides: ComponentOverride, ComponentOverridePatch;
            mep_elements: MepElement, MepElementPatch;
            property_templates: PropertyTemplate, PropertyTemplatePatch;
            classification_systems: ClassificationSystem, ClassificationSystemPatch;
            properties: PropertySet, PropertySetPatch;
            classifications: ClassificationSet, ClassificationSetPatch;
            groups: Group, GroupPatch;
        }
    };
}

macro_rules! model_diff {
    ($($field:ident : $entity:ty, $patch:ty;)*) => {
        /// 🔺️ Sparse typed diff of a [`ModelSnapshot`]: one optional keyed delta per collection, absent = untouched.
        #[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema)]
        #[value(default)]
        #[artifact_schema(id = "s.bim.model")]
        pub struct ModelDiff {
            #[state(artifact)]
            #[value(skip_serializing_if = "Option::is_none")]
            pub project: Option<ProjectPatch>,
            $(
                #[state(artifact)]
                #[value(skip_serializing_if = "Option::is_none")]
                pub $field: Option<KeyedDelta<$entity, $patch>>,
            )*
        }

        impl MutationDiff<ModelSnapshot> for ModelDiff {}

        impl ColdMutationDiff<ModelSnapshot> for ModelDiff {
            fn apply(&self, unpublished: &mut ModelSnapshot, _capability: ApplyCapability) -> MutationApplyResult<()> {
                $(
                    let $field = self.$field.as_ref().filter(|delta| !delta.is_empty())
                        .map(|delta| delta.write_into(&unpublished.$field).map_err(|error| error.under([stringify!($field)])))
                        .transpose()?;
                )*
                if let Some(patch) = &self.project {
                    unpublished.project = patch.write(&unpublished.project);
                }
                $( if let Some(rows) = $field { unpublished.$field = rows; } )*
                Ok(())
            }

            fn absorb(&mut self, other: Self) {
                self.project = combine_patch::<Project, ProjectPatch>(self.project.take(), other.project);
                $( self.$field = combine(self.$field.take(), other.$field); )*
            }
        }

        impl DiffAlgebra<ModelSnapshot> for ModelDiff {
            fn is_empty(&self) -> bool {
                self.project.as_ref().is_none_or(<ProjectPatch as Patch<Project>>::is_empty) $( && self.$field.as_ref().is_none_or(KeyedDelta::is_empty) )*
            }
        }

        impl ColdDiffAlgebra<ModelSnapshot> for ModelDiff {
            fn inverse(&self, base: &ModelSnapshot) -> Self {
                Self {
                    project: self.project.as_ref().map(|patch| patch.restoring(&base.project)).filter(|patch| !<ProjectPatch as Patch<Project>>::is_empty(patch)),
                    $( $field: self.$field.as_ref().map(|delta| delta.inverse(&base.$field)).and_then(non_empty), )*
                }
            }
        }

        impl DiffRegions for ModelDiff {
            fn touches(&self) -> TouchedPaths {
                let mut paths = Vec::new();
                if let Some(patch) = &self.project {
                    paths.extend(patch.touched().into_iter().map(|field| format!("project/{field}")));
                }
                $( if let Some(delta) = &self.$field { paths.extend(delta.region_paths(stringify!($field))); } )*
                TouchedPaths::new(paths)
            }
        }

        /// 🧭️ The rows in which `before` and `after` differ, as the region paths a diff between them would touch: what a change nobody recorded (an undo, a peer's edit, a load) is walked by.
        pub fn touched_between(before: &ModelSnapshot, after: &ModelSnapshot) -> Vec<String> {
            let mut paths = Vec::new();
            if before.project != after.project {
                paths.push("project".to_string());
            }
            $(
                paths.extend(after.$field.iter().filter(|(id, row)| before.$field.get(id.as_str()) != Some(*row)).map(|(id, _)| format!("{}/{id}", stringify!($field))));
                paths.extend(before.$field.iter().filter(|(id, _)| after.$field.get(id.as_str()).is_none()).map(|(id, _)| format!("{}/{id}", stringify!($field))));
            )*
            paths
        }

        impl ModelDiff {
            $(
                /// 🏗️ A diff carrying one keyed entry of this collection.
                pub fn $field(id: impl Into<String>, entry: Entry<$entity, $patch>) -> Self {
                    Self { $field: Some(KeyedDelta::one(id, entry)), ..Self::default() }
                }
            )*
        }
    };
}

collections!(model_diff);
//#endregion 🔖️ModelDiff

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

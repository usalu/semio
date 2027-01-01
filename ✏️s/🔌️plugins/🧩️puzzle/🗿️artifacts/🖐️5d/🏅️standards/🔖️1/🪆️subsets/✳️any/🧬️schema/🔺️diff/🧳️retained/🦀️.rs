//! 🧳️ Funded sparse application of the Puzzle5d diff: row patches exchange their scalar fields through the shared row patch, nested row patches and nested list deltas apply as funded children of their host patch, every list delta applies through the shared funded list owner, and the full diff routes its fields in a fixed order under the central capability.
use super::{Puzzle5dDiff,Puzzle5dFastenerPatch,Puzzle5dFastenersDelta,Puzzle5dGrip2dPatch,Puzzle5dGrip3dPatch,Puzzle5dGripPatch,Puzzle5dGripsDelta,Puzzle5dKindCompatibilityDelta,Puzzle5dKindCompatibilityKey,Puzzle5dKindCompatibilityPatch,Puzzle5dMetaPatch,Puzzle5dPart2dPatch,Puzzle5dPart3dPatch,Puzzle5dPartPatch,Puzzle5dPartsDelta,Puzzle5dTargetVolumePatch,Puzzle5dTargetVolumesDelta};
use crate::standards::v1::subsets::any::schema::document_records::{kind_pair_key_byte,kind_pair_key_len,Puzzle5dCompatSpecificity,Puzzle5dFastener,Puzzle5dGrip,Puzzle5dGrip2d,Puzzle5dGrip3d,Puzzle5dKindCompatibility,Puzzle5dMeta,Puzzle5dPart,Puzzle5dPart2d,Puzzle5dPart3d,Puzzle5dPartAnchor,Puzzle5dScale,Puzzle5dTargetVolume};
use crate::standards::v1::subsets::any::schema::kind_catalogs::Puzzle5dKindCatalogsExtra;
use crate::standards::v1::subsets::any::schema::snapshot::Puzzle5dParts;
use crate::Puzzle5dSnapshot;
use protocol::{ApplyCapability,MutationMessage,RetainedDiff,RetainedDiffFragment,RetainedDiffApply,RetainedDiffPreflightAdvance,retained_mutation_demand_fits};
use replication::retained::{Done,Flight,Reply,RetainedKeyBytes,RetainedPatchDiffApply,RetainedRowPatch,conclude,native_child};
use replication::retained::list_editor::{ListNest,RetainedNestedList};
use replication::retained::patch::{RetainedNestScan,RetainedPatchNest};
use replication::retained_routed;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep}};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeDecodeProgress};
use semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot;
use std::marker::PhantomData;
use std::mem::size_of;

protocol::retained_empty_option_patch!(Puzzle5dMetaPatch { description });
protocol::retained_empty_option_patch!(Puzzle5dPart2dPatch { x, y, shape, radius, width, height, text, icon_kind, hidden, locked });
protocol::retained_empty_option_patch!(Puzzle5dPart3dPatch { origin, mesh_url, representation_id, orientation, scale, label });
protocol::retained_empty_option_patch!(Puzzle5dGrip2dPatch { angle, grip_kind, radius });
protocol::retained_empty_option_patch!(Puzzle5dGrip3dPatch { position, direction, radius, label });
protocol::retained_empty_option_patch!(Puzzle5dGripPatch { grip_kind, grip_2d, grip_3d });
protocol::retained_empty_option_patch!(Puzzle5dPartPatch { part_kind, anchor, part_2d, part_3d, grips });
protocol::retained_empty_option_patch!(Puzzle5dFastenerPatch { source, target, fastener_kind, gap, shift, rise, rotation, turn, tilt, x, y });
protocol::retained_empty_option_patch!(Puzzle5dTargetVolumePatch { origin, orientation, scale, hidden, locked });
protocol::retained_empty_option_patch!(Puzzle5dKindCompatibilityPatch { bidirectional, important, specificity });
protocol::retained_empty_option_patch!(Puzzle5dDiff { artifact, schema, domain, label, meta, kind_catalogs, kind_catalogs_extra, kind_compatibility, parts, fasteners, target_volumes });
protocol::retained_row_patch!(pub retained_meta_fields for Puzzle5dMetaPatch => Puzzle5dMeta { description: String });
protocol::retained_row_patch!(pub retained_part_2d_fields for Puzzle5dPart2dPatch => Puzzle5dPart2d { x: f64, y: f64, shape: Option<String>, radius: Option<f64>, width: Option<f64>, height: Option<f64>, text: Option<String>, icon_kind: Option<String>, hidden: Option<bool>, locked: Option<bool> });
protocol::retained_row_patch!(pub retained_part_3d_fields for Puzzle5dPart3dPatch => Puzzle5dPart3d { origin: [f64;3], mesh_url: Option<String>, representation_id: Option<String>, orientation: Option<[f64;4]>, scale: Option<Puzzle5dScale>, label: Option<String> });
protocol::retained_row_patch!(pub retained_grip_2d_fields for Puzzle5dGrip2dPatch => Puzzle5dGrip2d { angle: f64, grip_kind: Option<String>, radius: Option<f64> });
protocol::retained_row_patch!(pub retained_grip_3d_fields for Puzzle5dGrip3dPatch => Puzzle5dGrip3d { position: [f64;3], direction: Option<[f64;3]>, radius: Option<f64>, label: Option<String> });
protocol::retained_row_patch!(@build pub retained_grip_fields for Puzzle5dGripPatch => Puzzle5dGrip { grip_kind: Option<String> } nest[GripNest] extra[]);
protocol::retained_row_patch!(@build pub retained_part_fields for Puzzle5dPartPatch => Puzzle5dPart { part_kind: Option<String>, anchor: Puzzle5dPartAnchor } nest[PartNest] extra[]);
protocol::retained_row_patch!(pub retained_root_fields for Puzzle5dDiff => Puzzle5dSnapshot { domain: String, label: Option<String>, kind_catalogs: Option<store::os_store::artifact_child::ArtifactChild<SemioKitSnapshot>>, kind_catalogs_extra: Option<Puzzle5dKindCatalogsExtra> });
protocol::retained_row_patch!(pub retained_fastener_fields for Puzzle5dFastenerPatch => Puzzle5dFastener { source: String, target: String, fastener_kind: Option<String>, gap: f64, shift: f64, rise: f64, rotation: f64, turn: f64, tilt: f64, x: f64, y: f64 });
protocol::retained_row_patch!(pub retained_target_volume_fields for Puzzle5dTargetVolumePatch => Puzzle5dTargetVolume { origin: [f64;3], orientation: Option<[f64;4]>, scale: Option<Puzzle5dScale>, hidden: bool, locked: bool });
protocol::retained_row_patch!(pub retained_kind_compatibility_fields for Puzzle5dKindCompatibilityPatch => Puzzle5dKindCompatibility { bidirectional: bool, important: bool, specificity: Puzzle5dCompatSpecificity });

impl RetainedKeyBytes for Puzzle5dKindCompatibilityKey{fn key_len(&self)->usize{kind_pair_key_len(&self.source,&self.target)}fn key_byte(&self,at:usize)->u8{kind_pair_key_byte(&self.source,&self.target,at)}}

impl RetainedDiffFragment<Puzzle5dMeta> for Puzzle5dMetaPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dMeta,Puzzle5dMetaPatch>;}
impl RetainedDiffFragment<Puzzle5dPart2d> for Puzzle5dPart2dPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dPart2d,Puzzle5dPart2dPatch>;}
impl RetainedDiffFragment<Puzzle5dPart3d> for Puzzle5dPart3dPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dPart3d,Puzzle5dPart3dPatch>;}
impl RetainedDiffFragment<Puzzle5dGrip2d> for Puzzle5dGrip2dPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dGrip2d,Puzzle5dGrip2dPatch>;}
impl RetainedDiffFragment<Puzzle5dGrip3d> for Puzzle5dGrip3dPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dGrip3d,Puzzle5dGrip3dPatch>;}
impl RetainedDiffFragment<Puzzle5dFastener> for Puzzle5dFastenerPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dFastener,Puzzle5dFastenerPatch>;}
impl RetainedDiffFragment<Puzzle5dTargetVolume> for Puzzle5dTargetVolumePatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dTargetVolume,Puzzle5dTargetVolumePatch>;}
impl RetainedDiffFragment<Puzzle5dKindCompatibility> for Puzzle5dKindCompatibilityPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dKindCompatibility,Puzzle5dKindCompatibilityPatch>;}

protocol::retained_list_diff_fragment!(Puzzle5dFastenersDelta,Puzzle5dFastener,Vec<Puzzle5dFastener>);
protocol::retained_list_diff_fragment!(Puzzle5dTargetVolumesDelta,Puzzle5dTargetVolume,Vec<Puzzle5dTargetVolume>);
protocol::retained_list_diff_fragment!(Puzzle5dKindCompatibilityDelta,Puzzle5dKindCompatibility,Vec<Puzzle5dKindCompatibility>);
impl RetainedDiffFragment<Puzzle5dGrip> for Puzzle5dGripPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dGrip,Puzzle5dGripPatch>;}
impl RetainedDiffFragment<Puzzle5dPart> for Puzzle5dPartPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle5dPart,Puzzle5dPartPatch>;}
protocol::retained_list_diff_fragment!(Puzzle5dGripsDelta,Puzzle5dGrip,Vec<Puzzle5dGrip>);
protocol::retained_list_diff_fragment!(Puzzle5dPartsDelta,Puzzle5dPart,Puzzle5dParts);

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle5d apply lost its validated phase")}
include!("🪺️nested/🦀️.rs");
include!("🧭️router/🦀️.rs");

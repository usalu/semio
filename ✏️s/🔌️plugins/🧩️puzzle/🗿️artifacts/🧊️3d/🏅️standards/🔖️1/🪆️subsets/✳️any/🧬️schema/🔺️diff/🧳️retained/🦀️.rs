//! 🧳️ Funded sparse application of the Puzzle3d diff: row patches exchange their scalar fields through the shared row patch, the nested vortex and kind-compatibility lists apply through the shared funded nest, every list delta applies through the shared funded list owner, and the diff router composes all of them under the central capability.
use super::{Puzzle3dAttractionPatch,Puzzle3dAttractionsDelta,Puzzle3dDiff,Puzzle3dKindCompatibilityDelta,Puzzle3dKindCompatibilityKey,Puzzle3dKindCompatibilityPatch,Puzzle3dMetaPatch,Puzzle3dObjectPatch,Puzzle3dObjectsDelta,Puzzle3dReferencePatch,Puzzle3dReferencesDelta,Puzzle3dTargetVolumePatch,Puzzle3dTargetVolumesDelta,Puzzle3dVortexPatch,Puzzle3dVorticesDelta};
use semio_s_artifact_puzzle_3d_model::{kind_pair_key_byte,kind_pair_key_len,Puzzle3dAttraction,Puzzle3dCompatSpecificity,Puzzle3dKindCatalogs,Puzzle3dKindCompatibility,Puzzle3dMeta,Puzzle3dObject,Puzzle3dObjectAnchor,Puzzle3dReference,Puzzle3dReferenceSource,Puzzle3dScale,Puzzle3dTargetVolume,Puzzle3dVortex};
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use protocol::{ApplyCapability,MutationMessage,RetainedDiff,RetainedDiffFragment,RetainedDiffApply,RetainedDiffPreflightAdvance,retained_mutation_demand_fits};
use replication::retained::{Done,Flight,Reply,RetainedKeyBytes,RetainedPatchDiffApply,conclude};
use replication::retained_routed;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep}};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;

protocol::retained_empty_option_patch!(Puzzle3dDiff { artifact, schema, domain, meta, objects, attractions, target_volumes, references });
protocol::retained_empty_option_patch!(Puzzle3dMetaPatch { kind_catalogs, kind_compatibility });
protocol::retained_empty_option_patch!(Puzzle3dVortexPatch { vortex_kind, label, position, direction, radius, hidden, locked });
protocol::retained_empty_option_patch!(Puzzle3dObjectPatch { label, object_kind, anchor, origin, orientation, scale, mesh_url, vortices, hidden, locked });
protocol::retained_empty_option_patch!(Puzzle3dAttractionPatch { attracting, attracted, gap, shift, rise, rotation, turn, tilt, x, y });
protocol::retained_empty_option_patch!(Puzzle3dTargetVolumePatch { origin, orientation, scale, hidden, locked });
protocol::retained_empty_option_patch!(Puzzle3dReferencePatch { source, origin, width_world, locked, hidden });
protocol::retained_empty_option_patch!(Puzzle3dKindCompatibilityPatch { bidirectional, important, specificity });
protocol::retained_row_patch!(pub retained_domain_fields for Puzzle3dDiff => Puzzle3dSnapshot { domain: String });
protocol::retained_row_patch!(pub retained_meta_fields for Puzzle3dMetaPatch => Puzzle3dMeta { kind_catalogs: Option<Puzzle3dKindCatalogs> } nested{kind_compatibility: Puzzle3dKindCompatibilityDelta => Puzzle3dKindCompatibility, Vec<Puzzle3dKindCompatibility>});
protocol::retained_row_patch!(pub retained_vortex_fields for Puzzle3dVortexPatch => Puzzle3dVortex { vortex_kind: Option<String>, label: Option<String>, position: [f64;3], direction: Option<[f64;3]>, radius: Option<f64>, hidden: bool, locked: bool });
protocol::retained_row_patch!(pub retained_object_fields for Puzzle3dObjectPatch => Puzzle3dObject { label: Option<String>, object_kind: Option<String>, anchor: Puzzle3dObjectAnchor, origin: [f64;3], orientation: Option<[f64;4]>, scale: Option<Puzzle3dScale>, mesh_url: Option<String>, hidden: bool, locked: bool } nested{vortices: Puzzle3dVorticesDelta => Puzzle3dVortex, Vec<Puzzle3dVortex>});
protocol::retained_row_patch!(pub retained_attraction_fields for Puzzle3dAttractionPatch => Puzzle3dAttraction { attracting: String, attracted: String, gap: f64, shift: f64, rise: f64, rotation: f64, turn: f64, tilt: f64, x: f64, y: f64 });
protocol::retained_row_patch!(pub retained_target_volume_fields for Puzzle3dTargetVolumePatch => Puzzle3dTargetVolume { origin: [f64;3], orientation: Option<[f64;4]>, scale: Option<Puzzle3dScale>, hidden: bool, locked: bool });
protocol::retained_row_patch!(pub retained_reference_fields for Puzzle3dReferencePatch => Puzzle3dReference { source: Puzzle3dReferenceSource, origin: [f64;3], width_world: f64, locked: bool, hidden: bool });
protocol::retained_row_patch!(pub retained_kind_compatibility_fields for Puzzle3dKindCompatibilityPatch => Puzzle3dKindCompatibility { bidirectional: bool, important: bool, specificity: Puzzle3dCompatSpecificity });

impl RetainedKeyBytes for Puzzle3dKindCompatibilityKey{fn key_len(&self)->usize{kind_pair_key_len(&self.source,&self.target)}fn key_byte(&self,at:usize)->u8{kind_pair_key_byte(&self.source,&self.target,at)}}

impl RetainedDiffFragment<Puzzle3dMeta> for Puzzle3dMetaPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle3dMeta,Puzzle3dMetaPatch>;}
impl RetainedDiffFragment<Puzzle3dVortex> for Puzzle3dVortexPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle3dVortex,Puzzle3dVortexPatch>;}
impl RetainedDiffFragment<Puzzle3dObject> for Puzzle3dObjectPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle3dObject,Puzzle3dObjectPatch>;}
impl RetainedDiffFragment<Puzzle3dAttraction> for Puzzle3dAttractionPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle3dAttraction,Puzzle3dAttractionPatch>;}
impl RetainedDiffFragment<Puzzle3dTargetVolume> for Puzzle3dTargetVolumePatch{type FragmentApply=RetainedPatchDiffApply<Puzzle3dTargetVolume,Puzzle3dTargetVolumePatch>;}
impl RetainedDiffFragment<Puzzle3dReference> for Puzzle3dReferencePatch{type FragmentApply=RetainedPatchDiffApply<Puzzle3dReference,Puzzle3dReferencePatch>;}
impl RetainedDiffFragment<Puzzle3dKindCompatibility> for Puzzle3dKindCompatibilityPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle3dKindCompatibility,Puzzle3dKindCompatibilityPatch>;}

protocol::retained_list_diff_fragment!(Puzzle3dVorticesDelta,Puzzle3dVortex,Vec<Puzzle3dVortex>);
protocol::retained_list_diff_fragment!(Puzzle3dObjectsDelta,Puzzle3dObject,Vec<Puzzle3dObject>);
protocol::retained_list_diff_fragment!(Puzzle3dAttractionsDelta,Puzzle3dAttraction,Vec<Puzzle3dAttraction>);
protocol::retained_list_diff_fragment!(Puzzle3dTargetVolumesDelta,Puzzle3dTargetVolume,Vec<Puzzle3dTargetVolume>);
protocol::retained_list_diff_fragment!(Puzzle3dReferencesDelta,Puzzle3dReference,Vec<Puzzle3dReference>);
protocol::retained_list_diff_fragment!(Puzzle3dKindCompatibilityDelta,Puzzle3dKindCompatibility,Vec<Puzzle3dKindCompatibility>);

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle3d apply lost its validated phase")}
include!("🧭️router/🦀️.rs");

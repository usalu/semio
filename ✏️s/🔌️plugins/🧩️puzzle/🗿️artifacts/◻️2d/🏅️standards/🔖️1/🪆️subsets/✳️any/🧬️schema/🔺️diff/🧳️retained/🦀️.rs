//! 🧳️ Funded sparse application of the Puzzle2d row-patch fragments: meta, node scalars, edges, target regions and kind compatibility exchange through the shared row patch under the central capability.
use super::{Puzzle2dDiff,Puzzle2dKindCompatibilityKey,Puzzle2dHandlePatch,Puzzle2dEdgePatch,Puzzle2dEdgesDelta,Puzzle2dKindCompatibilityPatch,Puzzle2dNodePatch,Puzzle2dTargetRegionPatch,Puzzle2dHandlesDelta,Puzzle2dKindCompatibilityDelta,Puzzle2dMetaPatch,Puzzle2dNodesDelta,Puzzle2dTargetRegionsDelta};
use crate::standards::v1::subsets::any::schema::records::{kind_pair_key_byte,kind_pair_key_byte_step,kind_pair_key_len,Puzzle2dHandle,Puzzle2dCompatSpecificity,Puzzle2dEdge,Puzzle2dKindCatalogs,Puzzle2dKindCompatibility,Puzzle2dMeta,Puzzle2dNode,Puzzle2dNodeAnchor,Puzzle2dTargetRegion};
use crate::Puzzle2dSnapshot;
use protocol::{RetainedDiff,ApplyCapability,MutationMessage,RetainedDiffFragment,RetainedDiffApply,RetainedDiffPreflightAdvance,retained_mutation_demand_fits};
use replication::retained::{Done,Flight,Reply,RetainedKeyBytes,RetainedListDiffApply,RetainedListEdits,RetainedPatchDiffApply,conclude};
use replication::retained::list_editor::RetainedListStore;
use replication::retained_routed;
use semio_framework_value_persistent::list::PagedList;
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,RetainedWorkOutcome,RetirementPollExit,ValueError,ValueRefusalKind,paged::PagedUtf8,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep}};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeDecodeProgress};
use std::mem::size_of;

type Text=PagedUtf8<{usize::MAX}>;
protocol::retained_empty_option_patch!(Puzzle2dMetaPatch { manifest_id, kind_compatibility, kind_catalogs });
protocol::retained_empty_option_patch!(Puzzle2dNodePatch { node_kind, shape, x, y, radius, width, height, text, icon_kind, root, scale, visible, locked, anchor, handles });
protocol::retained_empty_option_patch!(Puzzle2dHandlePatch { handle_kind, angle, radius, color, icon_kind, scale, visible, locked });
protocol::retained_empty_option_patch!(Puzzle2dEdgePatch { source, target, edge_kind, gap, shift, rise, rotation, turn, tilt, x, y, source_tip, target_tip, visible, locked });
protocol::retained_empty_option_patch!(Puzzle2dTargetRegionPatch { x, y, width, height, label, hidden, locked });
protocol::retained_empty_option_patch!(Puzzle2dKindCompatibilityPatch { bidirectional, important, specificity });
protocol::retained_row_patch!(pub retained_meta_fields for Puzzle2dMetaPatch => Puzzle2dMeta { manifest_id: Option<Text>, kind_catalogs: Option<Puzzle2dKindCatalogs> });
protocol::retained_row_patch!(pub retained_node_fields for Puzzle2dNodePatch => Puzzle2dNode { node_kind: Option<Text>, shape: Option<Text>, x: f64, y: f64, radius: Option<f64>, width: Option<f64>, height: Option<f64>, text: Option<Text>, icon_kind: Option<Text>, root: Option<bool>, scale: Option<f64>, visible: Option<bool>, locked: Option<bool>, anchor: Puzzle2dNodeAnchor });
protocol::retained_row_patch!(pub retained_handle_fields for Puzzle2dHandlePatch => Puzzle2dHandle { handle_kind: Option<Text>, angle: f64, radius: Option<f64>, color: Option<Text>, icon_kind: Option<Text>, scale: Option<f64>, visible: Option<bool>, locked: Option<bool> });
protocol::retained_row_patch!(pub retained_edge_fields for Puzzle2dEdgePatch => Puzzle2dEdge { source: Text, target: Text, edge_kind: Option<Text>, gap: f64, shift: f64, rise: f64, rotation: f64, turn: f64, tilt: f64, x: f64, y: f64, source_tip: Option<Text>, target_tip: Option<Text>, visible: Option<bool>, locked: Option<bool> });
protocol::retained_row_patch!(pub retained_target_region_fields for Puzzle2dTargetRegionPatch => Puzzle2dTargetRegion { x: f64, y: f64, width: f64, height: f64, label: Option<Text>, hidden: bool, locked: bool });
protocol::retained_row_patch!(pub retained_kind_compatibility_fields for Puzzle2dKindCompatibilityPatch => Puzzle2dKindCompatibility { bidirectional: bool, important: bool, specificity: Puzzle2dCompatSpecificity });

impl RetainedKeyBytes for Puzzle2dKindCompatibilityKey{fn key_len(&self)->usize{kind_pair_key_len(&self.source,&self.target)}fn key_byte(&self,at:usize)->u8{kind_pair_key_byte(&self.source,&self.target,at)}fn key_byte_step(&self,at:usize,cursor:&mut protocol::RetainedKeyByteCursor)->std::task::Poll<u8>{kind_pair_key_byte_step(&self.source,&self.target,at,cursor)}}
type List<R>=PagedList<R,{usize::MAX}>;
protocol::retained_list_diff_fragment!(Puzzle2dEdgesDelta,Puzzle2dEdge,List<Puzzle2dEdge>);
protocol::retained_list_diff_fragment!(Puzzle2dTargetRegionsDelta,Puzzle2dTargetRegion,List<Puzzle2dTargetRegion>);
protocol::retained_list_diff_fragment!(Puzzle2dKindCompatibilityDelta,Puzzle2dKindCompatibility,List<Puzzle2dKindCompatibility>);
protocol::retained_list_diff_fragment!(Puzzle2dHandlesDelta,Puzzle2dHandle,List<Puzzle2dHandle>);

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"Puzzle2d patch apply lost its validated phase")}
include!("🪺️nested/🦀️.rs");
include!("🏘️nodes/🦀️.rs");
include!("🧭️router/🦀️.rs");
nested_list_patch_apply!(
 #[doc="🚦️ The meta fragment stages its two sparse fields, then applies the nested kind-compatibility list delta through the keyed list owner, and closes the list first."]
 Puzzle2dMetaApply,Puzzle2dMeta,Puzzle2dMetaPatch,kind_compatibility,Puzzle2dKindCompatibility,Puzzle2dKindCompatibilityDelta);
nested_list_patch_apply!(
 #[doc="🔵️ The node fragment stages its scalar fields, then applies the nested handles list delta through the keyed list owner, and closes the list first."]
 Puzzle2dNodeApply,Puzzle2dNode,Puzzle2dNodePatch,handles,Puzzle2dHandle,Puzzle2dHandlesDelta);
impl RetainedDiffFragment<Puzzle2dHandle> for Puzzle2dHandlePatch{type FragmentApply=RetainedPatchDiffApply<Puzzle2dHandle,Puzzle2dHandlePatch>;}
impl RetainedDiffFragment<Puzzle2dEdge> for Puzzle2dEdgePatch{type FragmentApply=RetainedPatchDiffApply<Puzzle2dEdge,Puzzle2dEdgePatch>;}
impl RetainedDiffFragment<Puzzle2dTargetRegion> for Puzzle2dTargetRegionPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle2dTargetRegion,Puzzle2dTargetRegionPatch>;}
impl RetainedDiffFragment<Puzzle2dKindCompatibility> for Puzzle2dKindCompatibilityPatch{type FragmentApply=RetainedPatchDiffApply<Puzzle2dKindCompatibility,Puzzle2dKindCompatibilityPatch>;}

macro_rules! retained_list_edits{($($delta:ty),*)=>{$(
 impl RetainedListEdits for $delta{
  fn removed_len(&self)->usize{self.removed.len()}
  fn removed(&self,index:usize)->usize{self.removed[index].index}
  fn moved_len(&self)->usize{self.moved.len()}
  fn moved(&self,index:usize)->(usize,usize){(self.moved[index].from,self.moved[index].to)}
  fn inserted_len(&self)->usize{self.inserted.len()}
  fn inserted(&self,index:usize)->usize{self.inserted[index].index}
 }
)*}}
retained_list_edits!(Puzzle2dHandlesDelta,Puzzle2dNodesDelta,Puzzle2dEdgesDelta,Puzzle2dTargetRegionsDelta,Puzzle2dKindCompatibilityDelta);

#[cfg(test)]
mod retained_key_step_tests {
    use super::*;

    #[test]
    fn compatibility_key_steps_across_both_paged_halves() {
        let key = Puzzle2dKindCompatibilityKey { source: "🧩ä".repeat(1500).into(), target: "β🌎".repeat(1500).into() };
        let mut cursor = protocol::RetainedKeyByteCursor::default();
        let mut pending = 0;
        for at in 0..key.key_len() {
            loop {
                match key.key_byte_step(at, &mut cursor) {
                    std::task::Poll::Ready(byte) => { assert_eq!(byte, key.key_byte(at)); break; }
                    std::task::Poll::Pending => { pending += 1; assert!(pending <= key.key_len()); }
                }
            }
        }
        assert!(pending >= 2);
    }
}

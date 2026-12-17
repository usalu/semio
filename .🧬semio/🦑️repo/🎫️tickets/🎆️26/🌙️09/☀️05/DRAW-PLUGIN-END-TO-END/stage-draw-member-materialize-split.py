from pathlib import Path
import difflib
ticket=Path(__file__).resolve().parent;root=Path.cwd().resolve()
draw=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing")
decode=draw/"🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/📨️wire/📥️decode"
native=decode/"🧬️native"
paths=[Path("🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🦀️.rs"),Path("🧰️framework/🔨️modules/🎒️pack/🔤️json/🦀️.rs"),decode/"🦀️.rs",decode/"📦️packages/🦀️rust/Cargo.toml",native/"🦀️.rs",native/"📦️packages/🦀️rust/Cargo.toml",draw/"Cargo.toml",draw/"Cargo.lock",Path("📋️build-owners.json"),Path("🌎️hub/Cargo.lock"),Path("✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock"),Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock"),Path("✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock")]
old={p:p.read_text() if p.exists() else "" for p in paths};new=dict(old)
def edit(p,a,b):
 assert new[p].count(a)==1,(str(p),a[:150],new[p].count(a));new[p]=new[p].replace(a,b)
receiving,facade,wrapper,manifest,native_source,native_manifest,workspace,lock,owners,*other_locks=paths
edit(receiving,"use semio_framework_value_native_receiving_original::NativeReceivingOriginal;","pub use semio_framework_value_native_receiving_original::NativeReceivingOriginal;")
a="pub struct OriginalJsonReceiving<M:NativeReceive<DslValue>+Sync>{"
alias="""/// 🧩️ A typed recipient can advance in its owning compilation unit without changing the original turn.
pub type JsonTypedAdvance<M> = for<'a,'b,'c,'d> fn(&'a mut NativeReceivingOriginal<DslValue,M>, &'b mut NativeDecodeControl<'c>, semio_framework_value::native_decoding::owned::OriginalSourceTurnWitness<'d>, usize, u64, RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>;

"""
edit(receiving,a,alias+a)
a=""" pub fn advance(&mut self,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value::native_decoding::owned::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
  let poll=match self.advance_turn(control,witness,body,maximum_work_units,g)"""
b=""" pub fn advance(&mut self,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value::native_decoding::owned::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
  self.advance_with(control,witness,body,maximum_work_units,g,NativeReceivingOriginal::<DslValue,M>::advance)
 }
 /// 🧷️ Advances the same state machine with a first-party typed receiving boundary.
 pub fn advance_with(&mut self,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value::native_decoding::owned::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant,typed:JsonTypedAdvance<M>)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
  let poll=match self.advance_turn(control,witness,body,maximum_work_units,g,typed)"""
edit(receiving,a,b)
a="fn advance_turn(&mut self,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value::native_decoding::owned::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->"
b="fn advance_turn(&mut self,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value::native_decoding::owned::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant,typed:JsonTypedAdvance<M>)->"
edit(receiving,a,b)
a="let poll=owner.advance(control,witness,body,maximum_work_units,g);"
b="let poll=typed(owner,control,witness,body,maximum_work_units,g);"
edit(receiving,a,b)
edit(facade,"pub use original_receiving::{OriginalJsonReceiving,JsonInputPolicy,close_native_receiver};","pub use original_receiving::{OriginalJsonReceiving,JsonInputPolicy,JsonTypedAdvance,NativeReceivingOriginal,close_native_receiver};")
edit(wrapper,"receiver.advance(context, witness, body, work, grant)","receiver.advance_with(context, witness, body, work, grant, semio_draw_member_materialize::advance)")
edit(manifest,"[dependencies]\n","[dependencies]\nsemio-draw-member-materialize = { workspace = true }\n")
new[native_source]="""//! 🧬️ Draw member native materialization advances under its original decoder turn.

use semio_framework_pack_json::NativeReceivingOriginal;
use semio_framework_value::{DslValue,RetainedCloneGrant,RetainedCloneStep,RetainedWorkPoll,native_decoding::owned::OriginalSourceTurnWitness};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,NativeReceivingFailure};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

/// 🪜️ Advances only the typed recipient under the caller's existing Source and grants.
#[inline(never)]
pub fn advance(receiver:&mut NativeReceivingOriginal<DslValue,DrawingMutation>,control:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,work:u64,grant:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
    receiver.advance(control,witness,body,work,grant)
}
"""
new[native_manifest]="""[package]
workspace = "../../../../../../../../../../../.."
name = "semio-draw-member-materialize"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Draw member native mutation materialization"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-pack-json = { workspace = true }
semio-framework-value = { workspace = true }
semio-framework-value-native-owned = { workspace = true }
semio-s-artifact-draw-drawing-mutations = { workspace = true }
"""
member='    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/📨️wire/📥️decode/📦️packages/🦀️rust",'
new_member='    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/📨️wire/📥️decode/🧬️native/📦️packages/🦀️rust",'
edit(workspace,member,member+"\n"+new_member)
dep='[workspace.dependencies.semio-draw-member-decode]\npath = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/📨️wire/📥️decode/📦️packages/🦀️rust"'
newdep='[workspace.dependencies.semio-draw-member-materialize]\npath = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/📨️wire/📥️decode/🧬️native/📦️packages/🦀️rust"'
edit(workspace,dep,dep+"\n\n"+newdep)
entry='''name = "semio-draw-member-decode"
version = "0.1.0"
dependencies = [
 "semio-framework-pack-json",'''
edit(lock,entry,entry.replace(' "semio-framework-pack-json",',' "semio-draw-member-materialize",\n "semio-framework-pack-json",'))
anchor='''[[package]]
name = "semio-font-anta-latin-ext-regular"'''
native_entry='''[[package]]
name = "semio-draw-member-materialize"
version = "0.1.0"
dependencies = [
 "semio-framework-pack-json",
 "semio-framework-value",
 "semio-framework-value-native-owned",
 "semio-s-artifact-draw-drawing-mutations",
]

'''
edit(lock,anchor,native_entry+anchor)
for other in other_locks:
 edit(other,entry,entry.replace(' "semio-framework-pack-json",',' "semio-draw-member-materialize",\n "semio-framework-pack-json",'))
 edit(other,anchor,native_entry+anchor)
anchor='''    {
      "name": "semio-draw-mutation-bridge",'''
entry='''    {
      "name": "semio-draw-member-materialize",
      "root": "'''+str(native_manifest.parent)+'''",
      "manifest": "'''+str(native_manifest)+'''",
      "packages": []
    },
'''
edit(owners,anchor,entry+anchor)
patch="".join("".join(difflib.unified_diff(old[p].splitlines(keepends=True),new[p].splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p))) for p in paths)
(ticket/"draw-member-materialize-split.DRAFT.patch").write_text(patch)
print("Staged neutral typed receiving seam and separate Draw materializer; not applied.")

#!/usr/bin/env python3
"""One working copy per edit: batch items after the first take over the staged post. `check` verifies anchors, `apply` writes. Run `apply.py apply` first: the edit is in place only with atomic apply."""
import os, sys

ROOT = os.path.abspath(__file__).split("/.🧬semio/")[0]
STORE = f"{ROOT}/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
BUNDLE = f"{STORE}/⚙️engine/🧳️bundle/🦀️.rs"
PUBLICATION = f"{STORE}/🎮️one-item/📬️publication/🦀️.rs"
OWNERS = f"{STORE}/📬️paged-one-item/📬️owners/🦀️.rs"
COLD = f"{STORE}/📬️paged-one-item/❄️cold-apply/🦀️.rs"
DRAW = f"{ROOT}/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🦀️.rs"

files = {}
missing = []

def text(path):
    if path not in files:
        files[path] = open(path, encoding="utf-8").read()
    return files[path]

def replace(path, old, new, count=1):
    source = text(path)
    if new in source:
        return
    if source.count(old) != count:
        missing.append(f"{path}: {source.count(old)} matches, expected {count}, of {old[:100]!r}")
        return
    files[path] = source.replace(old, new)

def after_line(path, start, added):
    """Inserts `added` behind the one line that starts with `start`."""
    source = text(path)
    if added in source:
        return
    lines = source.split("\n")
    at = [index for index, line in enumerate(lines) if line.startswith(start)]
    if len(at) != 1:
        missing.append(f"{path}: {len(at)} lines start with {start[:100]!r}")
        return
    lines.insert(at[0] + 1, added)
    files[path] = "\n".join(lines)

after_line(PUBLICATION, "pub trait ArtifactStoreOneItemPreparation<P, Mutation>: Send {",
    "    /// 🫳️ Takes over the post the batch staged, as the state this item edits; a preparation that works from its base read declines.\n    fn adopt_staged(&mut self, staged: Arc<P>) -> Result<(), Arc<P>> { Err(staged) }")
after_line(PUBLICATION, "pub trait ArtifactStoreOneItemPreparationFactory<P, Mutation>: FactoryRetirement + Send + Sync {",
    "    /// 🪢️ Whether the preparation of `mutation` accepts [`ArtifactStoreOneItemPreparation::adopt_staged`].\n    fn adopts_staged(&self, _mutation: &Mutation) -> bool { false }")
after_line(PUBLICATION, "pub trait ArtifactStoreBatchItemAuthority<P, Mutation>: Send + Sync {",
    "    fn adopts_staged(&self, _input: &Self::Input) -> bool { false }")
after_line(PUBLICATION, "pub trait ArtifactStoreBatchSource<P, Mutation>: Send {",
    "    fn next_adopts_staged(&self) -> bool { false }")
replace(PUBLICATION, "    fn input_retirement_work(&self, input: &Mutation) -> Result<u64, ValueError> { self.retirement.retire_owned_work_demand(input) }\n",
    "    fn input_retirement_work(&self, input: &Mutation) -> Result<u64, ValueError> { self.retirement.retire_owned_work_demand(input) }\n    fn adopts_staged(&self, input: &Mutation) -> bool { self.preparation.as_ref().adopts_staged(input) }\n")
replace(PUBLICATION, "    fn remaining(&self) -> usize { self.inputs.len() + self.paged_inputs.as_ref().map_or(0, ArtifactMutationPages::len) }\n",
    "    fn remaining(&self) -> usize { self.inputs.len() + self.paged_inputs.as_ref().map_or(0, ArtifactMutationPages::len) }\n    fn next_adopts_staged(&self) -> bool { self.authority.as_ref().zip(self.input(0)).is_some_and(|(authority, input)| authority.adopts_staged(input)) }\n")

replace(BUNDLE, "                let base = batch_item_base(store, staged_root)?;\n",
    "                let adopt = staged_root.is_some() && publication.source.as_ref().is_some_and(|source| source.next_adopts_staged());\n                let base = batch_item_base(store, if adopt { None } else { staged_root })?;\n")
replace(BUNDLE, "                        publication.preparation = Some(preparation);\n",
    "                        let mut preparation = preparation;\n                        if adopt {\n                            let declined = publication.stage.as_mut().and_then(|stage| stage.post.take()).and_then(|staged| preparation.adopt_staged(staged).err());\n                            if let Some(staged) = declined {\n                                if let Some(stage) = publication.stage.as_mut() { stage.post = Some(staged); }\n                                publication.fault = Some(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, \"batched preparation declined the staged post it claimed\"));\n                                publication.preparation = Some(preparation);\n                                publication.begin_close();\n                                return Ok(ArtifactStoreOneItemAdvance::PreparationRefused);\n                            }\n                        }\n                        publication.preparation = Some(preparation);\n")

replace(OWNERS, "    returned_post: ManuallyDrop<Option<Arc<P>>>,\n", "    pub staged: ManuallyDrop<Option<Arc<P>>>,\n    returned_post: ManuallyDrop<Option<Arc<P>>>,\n")
replace(OWNERS, "            && self.returned_post.is_none()\n", "            && self.returned_post.is_none()\n            && self.staged.is_none()\n")
source = text(OWNERS)
if "staged: ManuallyDrop::new(None)" not in source:
    if source.count("returned_post: ManuallyDrop::new(") != 3:
        missing.append(f"{OWNERS}: expected 3 constructors, found {source.count('returned_post: ManuallyDrop::new(')}")
    else:
        files[OWNERS] = source.replace("returned_post: ManuallyDrop::new(", "staged: ManuallyDrop::new(None), returned_post: ManuallyDrop::new(")
replace(OWNERS, "            return nested(returned_post_demands(&self.returned_post, &self.snapshot_retirement)?);\n        }\n",
    "            return nested(returned_post_demands(&self.returned_post, &self.snapshot_retirement)?);\n        }\n        if self.staged.is_some() {\n            return nested(RetirementDemand { copy_bytes: 2 * size_of::<Arc<P>>(), depth: 1, ..Default::default() });\n        }\n")
replace(OWNERS, "self.returned_edit.is_some() || self.returned_post.is_some() || ", "self.returned_edit.is_some() || self.returned_post.is_some() || self.staged.is_some() || ")
replace(OWNERS, "            if let Some(step) = close_returned_post(&mut self.returned_post, &self.snapshot_retirement, &mut self.active, &mut effect.nested(child))? { return Ok(step); }\n        }\n",
    "            if let Some(step) = close_returned_post(&mut self.returned_post, &self.snapshot_retirement, &mut self.active, &mut effect.nested(child))? { return Ok(step); }\n        }\n        if self.staged.is_some() && self.returned_post.is_none() {\n            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }\n            *self.returned_post = self.staged.take();\n            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * size_of::<Arc<P>>(), ..Default::default() }));\n        }\n")

replace(COLD, "                let outcome=ColdMutation::diff(mutation,base.get()).stamp_op_index(0);\n",
    "                let before:&S=match self.owners.staged.as_ref(){Some(staged)=>staged,None=>base.get()};\n                let outcome=ColdMutation::diff(mutation,before).stamp_op_index(0);\n")
replace(COLD, "let inverse=match ColdMutation::inverse(mutation,base.get()){", "let inverse=match ColdMutation::inverse(mutation,before){")
replace(COLD, "                let applied=apply_diff_cold(&diff,base.get());\n",
    "                let applied=match self.owners.staged.take().map(Arc::try_unwrap){\n                    None=>apply_diff_cold(&diff,base.get()),\n                    Some(Ok(mut owned))=>match apply_diff_cold_into(&diff,&mut owned){Ok(())=>Ok(owned),Err(error)=>{*self.owners.staged=Some(Arc::new(owned));Err(error)}},\n                    Some(Err(shared))=>{let applied=apply_diff_cold(&diff,&shared);*self.owners.staged=Some(shared);applied}\n                };\n")
replace(COLD, "    fn last_turn_work(&self)->u64{self.last_work}\n    fn has_pending_receiving_recovery(&self)->bool{false}\n",
    "    fn adopt_staged(&mut self,staged:Arc<S>)->Result<(),Arc<S>>{if self.phase!=ColdPreparationPhase::Decide||self.owners.staged.is_some(){return Err(staged);}*self.owners.staged=Some(staged);Ok(())}\n    fn last_turn_work(&self)->u64{self.last_work}\n    fn has_pending_receiving_recovery(&self)->bool{false}\n")
replace(COLD, "    fn preflight(&self, mutation: &M, lane: HistoryLane) -> Result<ArtifactStoreOneItemFootprint, String> {\n        if lane != HistoryLane::Document {\n",
    "    fn adopts_staged(&self, mutation: &M) -> bool { <<M as ColdMutation<S>>::ReferenceDiff as semio_os_spr::ColdMutationDiff<S>>::REFUSAL_LEAVES_UNCHANGED && self.bounds.is_none() && !mutation.may_emit_foreign_steps() }\n\n    fn preflight(&self, mutation: &M, lane: HistoryLane) -> Result<ArtifactStoreOneItemFootprint, String> {\n        if lane != HistoryLane::Document {\n")

replace(DRAW, "    fn preflight(&self, mutation: &DrawingMutation, lane: store::os_store::store_schema::HistoryLane)",
    "    fn adopts_staged(&self, mutation: &DrawingMutation) -> bool {\n        store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory::adopts_staged(&DrawingCold::default(), mutation)\n    }\n\n    fn preflight(&self, mutation: &DrawingMutation, lane: store::os_store::store_schema::HistoryLane)")

replace(f"{STORE}/🧪️tests/🧪️tool-transaction/🦀️.rs", '#[path = "🧺️batch/🦀️.rs"]\nmod batch;\n', '#[path = "🧺️batch/🦀️.rs"]\nmod batch;\n#[path = "🧩️one-copy/🦀️.rs"]\nmod one_copy;\n')

mode = sys.argv[1] if len(sys.argv) > 1 else "check"
if missing:
    print("\n".join(missing))
    sys.exit(1)
if mode == "apply":
    for path, source in files.items():
        open(path, "w", encoding="utf-8").write(source)
    print(f"apply: wrote {len(files)} files")
else:
    print(f"check: every anchor matches, {len(files)} files would change")

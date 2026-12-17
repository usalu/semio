/** 🎯️ Composes range actor authority with a one-use, refusal-safe commit handoff. */
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
const input = ".cache/drauth", stage = ".cache/drtake";
const manifest = JSON.parse(await readFile(input + "/stage.json", "utf8"));
const paths = Object.keys(manifest.bases);
const sources = new Map(await Promise.all(paths.map(async (path) => [path, await readFile(input + "/tree/" + path, "utf8")])));
const owner = paths.find((path) => path.endsWith("🕹️ephemeral-interaction/🦀️.rs"));
const gate = paths.find((path) => path.endsWith("🌳️tree-range/🦀️.rs"));
const tests = paths.find((path) => path.endsWith("🌳️tree-range/🧪️tests/🦀️.rs"));
function change(path, before, after) {
  const prior = sources.get(path);
  if (prior.split(before).length !== 2) throw new Error("Missing unique anchor " + before.slice(0, 100));
  sources.set(path, prior.replace(before, after));
}
change(gate, "pub(super) struct TreeRangeActorSource(protocol::LocalInteractionIdentity);",
  "pub(super) struct TreeRangeActorSource {\n    current: protocol::LocalInteractionIdentity,\n    view: TreeRangeViewCut,\n}\n\n/// 🪪️ An authenticated body and tree owner retains these gesture revisions for its current activation.\n#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub(super) struct TreeRangeViewCut {\n    pub activation: u64,\n    pub request: u64,\n    pub expansion_revision: u64,\n    pub selection_revision: u64,\n}");
change(gate, "    pub(super) fn from_actor_capture(identity: protocol::LocalInteractionIdentity) -> Self { Self(identity) }",
  "    pub(super) fn from_actor_capture(current: protocol::LocalInteractionIdentity, view: TreeRangeViewCut) -> Self { Self { current, view } }");
change(gate, "    /// 🎯️ Transfers exactly one prepared selection after the actor revalidates the source.\n    pub fn take_for_commit(&mut self, lease: TreeRangeLease, source: &S) -> Option<T> {\n        if self.pending.as_ref().is_some_and(|pending| pending.lease == lease && &pending.source == source && pending.targets.is_some()) {\n            return self.pending.take()?.targets;\n        }\n        None\n    }",
  "    /// 🎯️ Gives the existing Store commit one owner. A refusal returns the same targets for retry.\n    pub fn commit_with<R, E>(&mut self, lease: TreeRangeLease, source: &S, apply: impl FnOnce(T) -> Result<R, (T, E)>) -> Result<Option<R>, E> {\n        let Some(pending) = self.pending.as_mut().filter(|candidate| candidate.lease == lease && &candidate.source == source) else {\n            return Ok(None);\n        };\n        let Some(targets) = pending.targets.take() else { return Ok(None); };\n        match apply(targets) {\n            Ok(applied) => {\n                self.pending = None;\n                Ok(Some(applied))\n            }\n            Err((targets, refusal)) => {\n                pending.targets = Some(targets);\n                Err(refusal)\n            }\n        }\n    }");
change(owner, "fn capture_tree_range_actor_source(&mut self) -> Option<tree_range::TreeRangeActorSource> {\n        self.capture_local_interaction_identity().map(tree_range::TreeRangeActorSource::from_actor_capture)\n    }",
  "fn capture_tree_range_actor_source(&mut self, view: tree_range::TreeRangeViewCut) -> Option<tree_range::TreeRangeActorSource> {\n        self.capture_local_interaction_identity().map(|identity| tree_range::TreeRangeActorSource::from_actor_capture(identity, view))\n    }");
let test = sources.get(tests);
test = test.replace("use super::*;", "use super::*;\n\nconst VIEW: TreeRangeViewCut = TreeRangeViewCut { activation: 3, request: 19, expansion_revision: 23, selection_revision: 29 };\n\nfn take<S: Eq, T>(candidates: &mut TreeRangeCandidates<S, T>, lease: TreeRangeLease, source: &S) -> Option<T> {\n    candidates.commit_with(lease, source, |targets| Ok::<T, (T, ())>(targets)).unwrap()\n}").replace(/\bcandidates\.take_for_commit\(/gu, "take(&mut candidates, ");
test = test.replace("TreeRangeActorSource::from_actor_capture(original.clone())", "TreeRangeActorSource::from_actor_capture(original.clone(), VIEW)").replace("TreeRangeActorSource::from_actor_capture(identity)", "TreeRangeActorSource::from_actor_capture(identity, VIEW)");
sources.set(tests, test + "\n#[test]\nfn refusal_keeps_exact_owner_until_one_store_acceptance() {\n    let mut candidates = TreeRangeCandidates::default();\n    let lease = candidates.begin(ORIGINAL).unwrap().0;\n    let targets = vec![3, 5, 7];\n    let allocation = targets.as_ptr();\n    candidates.finish(lease, &ORIGINAL, targets).unwrap();\n    let refused = candidates.commit_with(lease, &ORIGINAL, |targets| {\n        assert_eq!(targets.as_ptr(), allocation);\n        Err::<(), _>((targets, \"store unfunded\"))\n    });\n    assert_eq!(refused, Err(\"store unfunded\"));\n    let stale = Source { expansion: ORIGINAL.expansion + 1, ..ORIGINAL };\n    assert_eq!(candidates.commit_with::<(), ()>(lease, &stale, |_| panic!(\"foreign transaction\")), Ok(None));\n    let committed = candidates.commit_with(lease, &ORIGINAL, |targets| {\n        assert_eq!(targets.as_ptr(), allocation);\n        Ok::<usize, (Vec<i32>, ())>(targets.len())\n    });\n    assert_eq!(committed, Ok(Some(3)));\n    assert_eq!(candidates.commit_with::<(), ()>(lease, &ORIGINAL, |_| panic!(\"replayed transaction\")), Ok(None));\n}\n\n#[test]\nfn mounted_source_refuses_each_changed_view_cut() {\n    let identity = protocol::LocalInteractionIdentity { app_instance_id: 7, generation: 9, revision: [1;32], document_revision: [2;32], topology_revision: [3;32] };\n    let original = TreeRangeActorSource::from_actor_capture(identity.clone(), VIEW);\n    let mut candidates = TreeRangeActorCandidates::default();\n    let lease = candidates.begin(original.clone()).unwrap().0;\n    assert_eq!(candidates.finish(lease, &original, \"candidate\"), Ok(()));\n    for foreign in [\n        TreeRangeViewCut { activation: 4, ..VIEW },\n        TreeRangeViewCut { request: 20, ..VIEW },\n        TreeRangeViewCut { expansion_revision: 24, ..VIEW },\n        TreeRangeViewCut { selection_revision: 30, ..VIEW },\n    ] {\n        let stale = TreeRangeActorSource::from_actor_capture(identity.clone(), foreign);\n        assert_eq!(candidates.commit_with::<(), ()>(lease, &stale, |_| panic!(\"stale view cut\")), Ok(None));\n    }\n    assert_eq!(take(&mut candidates, lease, &original), Some(\"candidate\"));\n}\n");
for (const [path, source] of sources) {
  const base = manifest.bases[path];
  if (base !== null && new Bun.CryptoHasher("sha256").update(await readFile(path)).digest("hex") !== base) throw new Error("Stale local base " + path);
  if (base === null && await Bun.file(path).exists()) throw new Error("Unexpected live path " + path);
  const target = stage + "/tree/" + path;
  await mkdir(dirname(target), { recursive: true });
  await writeFile(target, source, { flag: "wx" });
}
await writeFile(stage + "/stage.json", JSON.stringify({ ...manifest, id: "draw-tree-range-commit-custody", title: "Draw Tree Range Commit Custody" }, null, 2) + "\n", { flag: "wx" });
console.log(sources.size + " guarded paths");

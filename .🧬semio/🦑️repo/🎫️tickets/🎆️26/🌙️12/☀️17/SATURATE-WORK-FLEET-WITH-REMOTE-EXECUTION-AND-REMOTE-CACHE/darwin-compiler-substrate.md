# Darwin Compiler Substrate (status 2026-12-17 ~18:00, g1-server)

## Outcome
No source was changed by this ticket. The brief assumed the funded APFSX lifecycle was idle; it is not. Another agent is actively landing
exactly this work (files below were written between 17:3x and 17:55 and the storage tree was still changing during my observation),
so a parallel implementation would have collided with it. Nothing was claimed or edited here.

## Observed state of the live implementation (design now in the tree)
Design chosen by the other agent (differs from the earlier "funded sibling" plan): an outer sparse APFS image (`mounted-image` backend, `parentOptionsV1`)
sized `capacity + 1 unit`, with the Rust partition nested inside it as a case-sensitive child (`withPersistentNativeNestedDirectoryV1`, schema
`🧹️cleanup/🎛️command/🧬️nested-directory.json`).
- Birth: `compiler/🍎️substrate/🌱️partition/🟦️.ts` `birthRepositoryDarwinRustPartitionV1`, called from `tool-setup/⌨️command/🟦️.ts:255` (setup-all authority only).
- Attach/open for compile: `openRepositoryDarwinRustPartitionV1` (retains parent + child), wired through `budget/📥️opening/♻️reset/🟦️.ts`.
- Envelope vs 32 GiB cap: resolved by quoting `selectDarwinRustCapacityV1 = floor(min(declared, free - hardWatermark - sparseAdmission(0) - parentOverhead))`
  (a sparse image only consumes used bytes), recovered exactly from the parent receipt by `recoverDarwinRustCapacityV1`; floor = workspace + artifact + 1 unit.
- Tests (json cases): `🌱️partition/🧪️tests/*.json` + `🟦️.test.ts`, `tool-setup/⌨️command/🧪️tests/rust-birth.{json,test.ts}`,
  `budget/📥️opening/🧪️tests/🍎️compiler-placement`, `budget/📂️paths/🧪️tests/🍎️short-placement.json`.

## Gaps seen at observation time (for the owner of that work)
1. `budget/📂️paths/📍️placement.ts` (edited ~17:3x) reads `placement.darwin.{homeEnvironment,directory,hashCharacters,mount,partition}` and
   `parentOverheadUnits` is read in `🌱️partition/🟦️.ts`, but `budget/📂️paths/🧬️placement.json` still has no `darwin` object: pending JSON edit.
2. Transition of the already published fold-safe partition: host still has `.cache/b/r/{fixed.dir,image.json(caseFold: insensitive),m,v,usage}`
   (103079215104 bytes). `selectDarwinRustSetupChildV1` refuses anything but absent or exact-capacity receipts, so a rebuildable cache needs an explicit
   retire-and-reborn step (contents are a cache) before the nested child can be born; not present in the tree yet.
3. A stranded 8 GiB image (`.cache/b/t/fixed.dmg` per `hdiutil info`, mounted at `.cache/b/birth-ed16.../m`) predates all this and is unrelated.
4. Third-party check: `hdiutil create -fs "Case-sensitive APFS"` / `diskutil info` `Personality: Case-sensitive APFS` is the oracle for the case mode;
   not run here to avoid touching live images.

## Verification on g1-server
- `repo doctor --only=storage,tools`: tools probe "not installed in this checkout" (info), storage probe timed out at 8 s (machine overloaded: many cargo/bun jobs); no errors.
- `repo fleet why-not-ready m16`: no longer `dependencies 3/5 ... 21d6df69`; now `native 1/5` with
  "live tree is not promoted: .../🔧️tools/🐙️semio/🔌️backend/🟦️.ts ENOENT" (transient live-tree flux), i.e. progressed past dependencies.
  The earlier ticket note records that the native fallback path avoided the 21d6df69 refusal.

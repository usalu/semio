ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H134/stage-4 (gate check pending (train); local check already green: debug-lines, dangling-imports, typecheck, tests 16.97 s)
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H134/stage-1b (gate check pending (train))
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H134/stage-1c (gate check pending (train))
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H134/stage-1d (gate check pending (train))
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H134/stage-1a (gate check pending (train); LAND LAST: its law test fails until 1b, 1c, 1d are live)
not ready: finding 2 (worker result not JSON) root cause found, fix not staged
not ready: finding 3 (store full, no-idle-machine) only store size measured, nothing staged

# Result H134

Nothing local was run after the coordinator rule; no stage was proved by test or typecheck (only stage-4 had its land check before the rule).

## 4. Bun cache trap (stage-4)
The launcher registry already sets BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, but the tool registry (every repo-started bun via runToolV1/runToolSyncV1/startToolV1) had set={} for bun and node, so ambient values passed through. Stage sets bun BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 and node NODE_DISABLE_COMPILE_CACHE=1 in tools/🔣️.json. Test tools/🧪️tests/🧱️compile-cache: set wins over ambient, agrees with launcher registry, and a real bun run through the registry leaves a shared cache dir empty while a bare bun fills it (>50 KB module). I could not reproduce the cross-root wrong-module symptom with a tsconfig-paths pair (bun resolved correctly), so the proof is the observable cache bypass.

## 1. Non-erasable TS (stages 1a-1d)
AST scan of all 25.8k tracked TS files (script T/🧰️scripts/H134/erasable-scan.ts): 1135 sites in 910 files: 1118 parameter properties (500 are one generated Refusal class), 13 enums, 2 namespaces, 2 export= (the export= and one namespace are in .d.ts ambient files, left alone). Codemod (erasable-fix.ts, erasable-batch.ts, erasable-enums.ts) rewrote every parameter property to explicit field + assignment after super, enums to const object plus type, and the 3d kernelGeometry namespace is now types-only (solidRef moved out; its one user in the semio engine updated). The generator template guard-helpers/🟦️.ts was edited so regeneration emits the new form. Left unchanged on purpose: the statutes fixture enum (test input). Stages: 1a repo products (39 files incl. the 3 reported sites, template, law test 🧪️tests/✂️erasable-sources, 7 new vectors in the strip-only fixture), 1b framework + .storybook (209), 1c generated plugin standards (599), 1d plugin apps, hub, teaching (61). Law: finder vs Node's stripTypeScriptTypes on all vectors, repo-wide finding list must be empty, every finder-clean candidate must be accepted by Node. Not yet run: typecheck of the codemod output (enum const-object member types such as Enum.Member used as types could surface) and the law itself.

## 2. Not-JSON worker result: root cause
Worker finish() in offload/🔬️checkout-test/👷️worker JSON.parses the stdout of "repo test-file --json -- file"; on failure it returns the raw streams unchanged, so the requester reports only "the result is not JSON" with no cause (client 🔌️client line ~66). So the 14 files print something other than one JSON document on the worker's stdout (test pollution or a crash before the verdict); the requester never sees stdout/stderr tail or exit code. Proposed fix (not staged): worker wraps any non-JSON stdout in a typed bilingual fault result with exit code and tails, requester detail.not-json carries them, plus a fixture test printing to stdout. Needs a schema change to the Result document.

## 3. Store
/Users/Shared/semio-store (v1) is 110 GiB (du 115200080 KB) on a volume with 75 GiB free (92 %). Per-origin/per-purpose breakdown, retention check and no-idle-machine claim analysis not done. Client side today: fleetStoreRefusalV1 matches 507 and runs locally for a 60 s window (offload/🈵️store-refusal); collect-then-admit is not implemented. No deletion was done.

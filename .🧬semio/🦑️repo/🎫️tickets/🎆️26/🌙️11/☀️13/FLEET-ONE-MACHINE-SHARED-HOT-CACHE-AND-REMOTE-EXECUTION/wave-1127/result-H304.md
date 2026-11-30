not ready: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H304/stage-1 (item (a) repo cargo in an overlay NOT fixed; H287 acceptance never ran). Gate check pending (train); would land after H282/stage-A. Lane retired at context limit; a fresh lane continues.

# Result H304 (handover)

## Stage /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H304/stage-1 (17 files, bases = live at ~19:00 11/29, stage.json written)
- (c) rust-change: new 🧭️ownership module (TOML manifests: [lib]/[[bin]]/build mounted source roots, workspace = explicit package.workspace else nearest ancestor [workspace], path/renamed/inherited deps). Graph gains workspaces + owners; rustCrateOfPathV1 uses owners; policy roots + 🌎️hub, 🎓️teaching; workspaceKinds (plugin artifacts checked with --lib); groups are one workspace each; rustArgumentsV1 adds --manifest-path for non-root workspace; source port also reads mounted roots (guard module's crate walk NOT updated).
- (b) checkout-test: gate kind cargo (policy type, schema enum, client class cargo, worker argv via rustGroupOfManifestsV1 + brokenParseCargoV1 result, fail on mixed workspaces); need class cargo (6144 MB cap) added to need schema and both fixture copies; gate port sends crate manifest paths and needMegabytes=jobs*1536; local fallback sets SEMIO_MACHINE_STATE_DIRECTORY (unproven).
- Tests: new rust-change/🧪️tests/🧭️ownership (fixture + Python oracle + cargo metadata third party), cargo worker test in checkout-test tests.

## Passed (coordinator, local, repo test-file on proof overlay T/🧰️scripts/H304/proof, offload never; workers answered only 'requeue'/no headroom)
ownership 5/0, rust-change 17/0, checkout-test 32/0. need-admission (na) and need-placement (np) were running when retired: rerun them. Typecheck never ran (use the train gate or an overlay typecheck).

## NOT done
- (a) repo cargo inside a land overlay: not fixed, not even reproduced. Known blockers from H297: overlay .cache mirror is symlinks (reset-intent check), overlay symlinks .cargo/node_modules/.🧬semio (custody refuses symlinks; try moving .cargo from overlay links to inputs in land policy), owner registry keys are checkout-relative manifest paths. Worker sets SEMIO_MACHINE_STATE_DIRECTORY; hypothesis: that alone removes the store error.
- Acceptance 'H287 stages COMPILE-PROVEN READY': not run.

## Acceptance harness
T/🧰️scripts/H304/accept/🧪️tests/🟦️.ts + proof-h287/bundle.json (stage-1..3 files). Regenerate proof: python3 T/🧰️scripts/H304/make-mirror-proof.py T/🧰️scripts/H304/proof /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H304/stage-1 (cwd = checkout). It builds the real worker overlay, scope, plan, then runs staged worker + real repo cargo per touched group, prints JSON lines (step overlay/scope/plan/group/verdict). Run as one test file on a worker (slot first): bun runner via T/🧰️scripts/H304/offload-proof.ts, FILE_BUDGET_MS=3600000, optional H304_GROUPS=0,1 to limit; or locally with repo test-file. Fix compile errors inside SP/H287 stages. Then delete T/🧰️scripts/H304/proof and W/🗑️generated/H304.

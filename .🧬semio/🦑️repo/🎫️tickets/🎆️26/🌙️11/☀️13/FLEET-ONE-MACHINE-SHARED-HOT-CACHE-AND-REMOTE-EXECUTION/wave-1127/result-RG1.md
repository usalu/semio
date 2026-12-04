ready to land: /Users/ueli/semio-wave-sp/1203/RG1/stage (queued `RG1 <stage> LP1b`; N9c, N9b, N9d, RM1c now also wait for RG1)

# RG1: rust gate selects only crates whose resolved dependencies changed

## Root cause
- `rustOwnersOfPathV1` gave a `Cargo.lock` (and any workspace `Cargo.toml`) to every member of its workspace: 199-202 crates for the semio artifact workspace. `rustClassifyV1` then marked them all unresolved, so the closure grew to 3459 dependents and `rustScopeV1` returned `unverified: "N crates > 400"`.
- The land gate printed that as `gate.unverified` = "NOT VERIFIED, host budget (188.37 s) expired", although no host budget ran out (the gate never started a group). Misleading and untyped.
- Host budget: per group `budgetSeconds` 1500, at most 24 crates per group, 4 groups in parallel, a hard cap of 400 crates per landing. Total time is therefore bounded by the cap; only the refusal was wrong.

## Fix (stage, no live edits)
- New `🦀️rust-change/🔒️lock/🟦️.ts`: own line reader of `[[package]]` entries (ids `name version (source)`, edges resolved), `rustLockSelectionV1` (members whose own entry changed, plus members that reach a changed package through non-member packages; member dependents are left to the gate closure), `rustWorkspaceSelectionV1` (workspace manifest edit confined to `[workspace.dependencies]`/`members`/`exclude` selects only members inheriting a changed key; any other table = every member).
- `🦀️rust-change/🟦️.ts`: `rustSelectionsV1` (per lock / workspace manifest path, before and after checkout roots), optional `selections` argument of `rustOwnersOfPathV1`, `rustTouchedCratesV1`, `rustClassifyV1`.
- `🦀️rust-change/🚦️gate/🟦️.ts`: `rustScopeOfV1` computes the selections (live root vs overlay); `rustGateV1` result carries `reason: "too-large"` when the scope is past the crate cap.
- `🚉️land/🔬️gates/🟦️.ts`: `landTouchedCratesV1` uses the selections; reason `"too-large"` flows through `landRustV1`, the gate row and the notice. `📖️texts`: new key `gate.too-large` (en/de: "too large for one landing ... split the stage"), `landUnverifiedKeyV1` maps it; schema enum of the gate row reason gains `too-large`.

## Tests (language-agnostic law + independent oracles)
- `🦀️rust-change/🧪️tests/🔒️lock/{🔣️.json,🐍️.py,🟦️.ts}`: 10 lock pairs and 7 workspace-manifest pairs with expected member sets; Python oracle (`tomllib` when available, line scan on python < 3.11, this host has 3.9); real third-party case: `cargo tree --offline --workspace --invert ext@0.1.1 --depth 1` on a real generated lockfile (nightly toolchain via `rustup which`, wrapper env cleared) equals the selection; scope closure test (leaf bump touches `a`, dependents `b`,`c`); too-large typed refusal test with texts en/de.
- Updated `🦀️rust-change/🧪️tests/🚉️land/*`: the lock case now edits a package (expected `plug-b`), plus two no-op lock cases (expected none); Python oracle compares package blocks.
- Overlay `~/.l/3f08/boot-RG1` (nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`): lock law 7/7 pass; rust-change tests 30 pass + 1 fail; land `🧪️tests/🟦️.ts` 74 tests: 71 pass, 3 timeouts at 5 s under load 50, the same 3 pass with `--timeout 60000` (one fails on live too at 5 s).
- Pre-existing red (also on live, not touched): `🦀️rust-change/🧪️tests/🧭️ownership/🟦️.ts` "staged change of a source mounted outside its manifest directory" (family groups appended to the plan).
- Typecheck (landTypecheckV1 on the 7 changed ts files, 42 files): 1 error, the only one counted is in `🧭️invocation/🗓️schedule/🟦️.ts(144)` (`dependencyReadmission`), not a file of this stage.

## Measured on the real staged locks (live semio lock as base, 199 workspace members)
- N9b lock (drops 17 dev edges): before 199 crates, now 17 crates (exactly the 17 crates whose edge went).
- N9d lock vs live: 18; vs its chain base (N9b): 1 crate (`semio-s-artifact-stdio-semio-flow-io`).
- N9c as restaged by RS5 no longer carries a lock (the lock moved to N9b/N9d); its own lock edit would have been the flow-io line = 1 crate.
- Selection takes about 0.7 s for the 700 KB lock.

## Notes for the train
- The stage overlaps queued LP1b, GI1, TO1, TY2b (land gates), H419u, H445A0c, H469 (texts, schema), R7d, D1 (rust gate). Three-way merge should be clean (my hunks are small and local); restage RG1 from live if refused stale.
- Dependents of the selected crates are still checked by the gate closure; N9b may still be large if its 17 crates have many dependents, but never past the cap silently: past 400 it is now `too-large: split`.

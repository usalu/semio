ready to land: FX12a (after MM2a2,MM2b2) and FX12b (after RR4b), both queued, precheck OK; the replay, broker and artifact reds are stale tests, the stub/seal red is one product-plus-test fault; two seal reds are newly unmasked (not mine, listed below)

# FX12 (12/05): the five reds of the compiler and component-pass test area

Proof: one `cp -cR` overlay (`~/.l/3f08/boot-FX12`, live + `.cache/f` fleet facts) for direct bun (`--timeout 120000`, pinned python 3.14.4, nice 15, transpiler cache off), then `repo stage test` on a live-based proof stage (`/Users/ueli/semio-wave-sp/1204/FX12/proof`) for the runner-only files. Both overlays deleted. No live file touched. The queued stages that already hold these files were stacked on, not duplicated: broker/replay tree = MM2a2, artifact tree = MM2b2, component-pass and stub tree = RR4b (TC1j already rewrites the 4th broker test to the grant-fit law).

## 1. available/broker (red on live: 4 fail, 17 pass)
- Cause: stale test. Live (03:06, with its law fixture and Python oracle in step) holds a granted unit while the warden sheds (danger always, guard with suspended subjects) unless the stall rescue forced it (the 12/05 suspend/resume thrash). `grantOpen` defaulted to `warden:()=>"danger"`, so three grant tests never started. The 4th (primary native link) is the grant-fit law: TC1j already rewrites it, so it stays red only until TC1j lands.
- Fix (FX12a): `grantOpen` runs at a calm warden; test title drops "whatever the warden level is"; new test pins the shedding hold (danger/guard+shedding hold, calm releases, stall rescue under danger admits).
- After (live + fix): 21 pass, 1 fail (only the TC1j-covered test).

## 2. replay (green in a clean overlay, red when the cwd is a checkout)
- Cause: environment gap. `compilerWrapperEnvironmentV1` resolves its workspace from `process.cwd()`, so a cwd inside a checkout makes the chain read that checkout's local fleet facts (endpoint 192.168.178.70 instead of the fixture's fleet.test), while the test compared against an environment-only resolution. Reproduced by giving the overlay `.cache/f/machine.json`+`cache-facts.json`: `Expected http://fleet.test:6094, Received http://192.168.178.70:6094`.
- Fix (FX12a): the fleet-tier test runs from a fresh system temp directory (chdir, restored in `finally`). No product change.
- After: 5 pass, with and without the checkout facts.

## 3. artifact (red on live: managed finals test; the shared-envelope cascade seen when two files run in one process is a runner artefact)
- Cause: stale test, same grant-fit law as 1: a strict native final that fits the whole parent grant while nothing runs is admitted (`alone`). The 4 GiB grant equals the cold final's forecast (4 GiB), so the test's "refused" expectation no longer held.
- Fix (FX12a): refusal is kept for no grant (waits) and for grants below the forecast (0, 3 GiB: refused); new test admits a final under a 5 GiB grant at available 0.
- After: 7 pass, 0 fail.

## 4+5. stub workspace owner / "Native graph planning admission closed": one cause
- Diagnosis of 5: not an admission bug and not load or the runner. `passHistoryProfileV1` plans every pass as a `repository` workspace with owner `relative(cwd, manifest)`. Stub workspaces live at `root/app`, `root/hub`, `root/w0` ..., so the owner is `app/Cargo.toml`, which the profile registry does not hold, and planning throws "Registered actual Cargo profile workspace owner required". Planning closes on that first failure; every graph/input operation still in flight then meets `check()` and surfaces "Native graph planning admission closed", which masks the cause. Only `Cargo.toml` (stub at the cwd itself) is registered. The artifact directory's location is not what decides it (the runner's is `/private/tmp/st501/...`, already outside the checkout): the premise of 4 is partly off, but a stub dir inside the checkout would still be wrong, so the stub now falls back to a system temp dir.
- Fix (FX12b): the driver gets an explicit `workspaceKind?: "repository" | "isolated"` option (default `repository`, the production path unchanged), threaded through the 5 `passHistoryProfileV1` sites and the new exported type `NativeBuildWorkspaceKindV1`; `runStub` passes `isolated`; `artifacts` is `SEMIO_TEST_ARTIFACT_DIR ?? mkdtemp(tmpdir())` (no non-null assertion on an unset variable, so direct bun works too).
- Before (`repo stage test`, seal file): 4 pass, 9 fail, 13 of 13 failure messages "Native graph planning admission closed".
- After: 11 pass, 2 fail; the retained case passes. `cargo-jobs` 1 pass, `parent` 5 pass.

## Newly unmasked (not caused by FX12; they were hidden behind the same planning abort) 
1. "the driver seals compiler provenance while independent stages run (artifact after-seal)": `cargo-unit-provenance-*` receipt is published (`files.length>0` is true, expected false) at seal test line 113.
2. "the driver recaptures an authenticated failed span (edited primary span pair)": `SEMIO_CONCURRENT_EDIT`, "An input of the failed Cargo pass was modified after Cargo started" from `failedPassConcurrentEditV1`.
Owners of the seal/failure-churn semantics (A2f/J1c lane) should look at these; I did not touch them.

## Stages
- FX12a `/Users/ueli/semio-wave-sp/1204/FX12/a/stage` (3 files, after MM2a2,MM2b2): broker, replay, artifact tests.
- FX12b `/Users/ueli/semio-wave-sp/1204/FX12/b/stage` (2 files, after RR4b): component-pass `🟦️.ts` (option + type + 5 sites, applied on RR4b's tree by exact rewrite because a plain 3-way merge conflicted on the neighbouring slot-wait line) and the stub `🟦️.ts` (applied on RR4b's tree; RR4b's stub tree is itself older than live's `writeStubWorkspaceFilesV1` factoring, RR4b's own business).
- Precheck: FX12a OK, FX12b OK. Stage typecheck: 1 error in the broker test (`Map` history typing at the cold-component test, pre-existing, not in my lines); the rest 0.
- Builders and proof stage kept in `/Users/ueli/semio-wave-sp/1204/FX12/` (`mkstage.py`, `mkstack.py`, `xform.py`, `run-stack.py`, `proof/`).

# RS82 (12/06): restage of queue positions 201-320, in place

Tools (ticket `🧰️scripts`): `RS82-restage.py` / `RS82-run.sh` (RS79's queue-sim three-way restage loop on my ids), `RS82-rs.py` (replace one conflict hunk with given text), `RS82-rebase-to-tip.py` (set a stage base to the simulated tip content). Scratch in `🗑️generated/RS82` (res/, tip*/).

## Final state (precheck plain, 12/06)
Every entry in 201-320 is OK except:
- FF1a, WD2e: knock-on of PS1a (now `chain-conflict` itself via SA1j/TY1i, position 112) and SC3s3d (position 183, SC chain). Their bases equal the simulated tip; they pass as soon as those roots are OK again. Not mine.
- CM1c2/CM1d/CM1e2: roots JH2b10, MM2b3, MM1g-b6 (RS81). CM2g, CM4d/e/k/m, CM2i: other lanes. Untouched.

## Per stage (cause -> resolution)
- MM1h1e: add-add on liveness oracle/tests (A1n adds the same files). Base set to A1n's content (stage is a pure addition on it).
- RR4e: component-pass; hunk 1 stage's consult/store passes + cur's `runPass(... lane?)` signature; hunk 2 stage's restore branch around cur's simplified `runCargoPassAttemptsV1(compile, ...)`.
- SC5s2e, RB1a3 (stage native* messages kept, cur's link* already common), TU1c: clean/union. TU1c: cur removed the repo-mcp library row, stage removes the test row: both rows dropped (stage rule: test rows leave the policy).
- RM1k: Cargo.toml union (mcp repository/stdio deps + `machine_state` alias).
- CL4a3 / CL4b2: stage's `seam` modules kept; `machine_state` is now an external crate on live, so run-record re-exports `machine_state::path`, script-runtime `pub use ...windows_child`, tests use `machine_state::path`; the new live `shared_store_root_vectors` test moved into CL4a3's companion test file (machine-state tests).
- SH1a: door script: stage's `machineStateStartV1` + live's `snapshotAdoptOriginV1(root, env)`.
- SH1b: Go namespace: live's consumer-schema neutral roots + stage's `formerRoots`.
- SH1e: README sentences from both sides appended (en, de).
- FQ1a2 / FQ1b2 / FQ2a: stage's admission/qualification/preflight + live's `evidence`, `onStage`, `launcherFleetReaderV1`, `remoteExecutionAvailableMegabytesV1`.
- FQ2c2: schema: stage's faults + live's `seed` capability; client: placement args + `onStage` upload stage.
- F1a2: stage renames crate `semio_framework_value` -> `_intrinsic`; live rewrote the two functions, so live's code with the rename applied.
- SK1a / SK1c: stage's action status/nothing/killed + live's widened `remote` (placement status) type; SK1c exit-code expectations (3) on top of live's new tests.
- GS1b: stage's `policy==="current"` slice line + live's sealed selected-graph read; mjs `roots` in project-never-sealed.
- WD2d: live (R8g) already implements the typed lost cause in the Rust twin. Took live's tick/store, added only the stage's schema-enum check in `lost_reason` and the store's use of it; test-seam exports `grace` and drops `own_start`. Stage's neutral vector tests unchanged.
- WD2e: help fixture union (stage `stall`, live `job`).
- FF1a: bound lines + live's flags in catalog; door main with live's reduced run-record (no job heartbeat), `ignoredV1` on the catches. Schema `required` now has both `needs` and `bound`.
- SK1b: stage `not-run` literal + live's `queued` helper.
- DG4a: image retirement. Live has its own cause-based retirement (`cause`, requester) next to the stage's ledger call; both kept (double bookkeeping possible). Needs a design review. DG4a also depends on N4b3, which cannot land (N4e missing, see RS79).

## Proof
None run. Reasons: queue load average 80-100, and `repo stage ...` overlays are live plus the single stage, not the simulated chain, so chain-based stages cannot be proven that way. Merges are precheck-clean and validated (no markers, JSON valid, no duplicate operations: `RS79-validate.py` 0 issues). The Rust merges (CL4a3/CL4b2 companion seam, RM1k, WD2d store/tick, F1a2) and DG4a are UNBUILT; possible compile breaks: repo-cli `test_seam` still names `super::machine_state::seam` while `machine_state` is an external crate on live.
No `.old` backups: restage wrote in place from the stage's own tree (originals reproducible from `🗑️generated/RS82/res/*/*.conflict`, deleted with the logs).

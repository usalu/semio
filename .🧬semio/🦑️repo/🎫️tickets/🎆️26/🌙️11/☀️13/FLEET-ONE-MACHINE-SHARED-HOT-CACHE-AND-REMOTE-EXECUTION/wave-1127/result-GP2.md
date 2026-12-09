# GP2 (12/08): GP1a red cause found, fix staged in a copy; GP1b restaged as its own test file

## Cause of the B170631 red (and of the red the running batch B021526 shows again)
- Test: `workspaces/cargo/tests` "current physical workspace admissions and selected nextest profiles match independent native documents". It reads `<root>/.config/nextest.toml`.
- Every land overlay (stage overlay and warm gate overlay) lacks `.config`: `overlay.inputs` of the land policy lists `.cargo`, `.devcontainer`, `.github` but not `.config`. `ENOENT .../warm-0/.config/nextest.toml` is in land-B021526.txt (gate run 3, FS1b+GP1a), the same ENOENT in `repo stage test` (overlay st-GP1-abcff3). It is green on live (live has the file), so the baseline compare calls it caused by the stage: GP1a touches `workspaces/cargo`, which pulls this test file into the affected set. Not GP1a code.
- Proof: with `.config` cloned into the overlay, `bun test` of that test (SEMIO_BUILD_MODE=prototype, artifact dir) = 1 pass 0 fail (before: ENOENT fail). Other reds of the file (batch owner publication parse count 5>4) are the known live reds (GP1c).

## Fix (copy, not touching GP1/a while B021526 runs): /Users/ueli/semio-wave-sp/1208/GP2/a (id GP1a, 7 files)
- GP1a as before (rebased 3-way on current live, launcher conflict resolved: live's `cargoPackageManifestArgumentsV1` kept, `requireCargoManifestAdmittedV1` call placed before it; texts merged by keeping both entries) plus:
- `land/🔣️.json` `overlay.inputs` gains `.config`; `land/📥️inputs/🧪️tests/🟦️.ts` checks `.config/nextest.toml` is held (policy + Python oracle) and exists.
- Bases refreshed against live at 03:3x (rebase.py in 1208/GP2 reruns the 3-way merge when live moves; run it before installing).
- To install after B021526 refuses GP1a: `rm -rf GP1/a/tree GP1/a/base; cp -R 1208/GP2/a/{tree,base,stage.json} GP1/a/` (rerun `python3 /Users/ueli/semio-wave-sp/1208/GP2/rebase.py /Users/ueli/semio-wave-sp/1208/GP2/a` first), then `head.py queue GP1a GP1b`.

## GP1b
- CM4q rewrote the same test file (spawn door tests replaced). GP1b now only ADDS a new file `stage-run/cargo/tests/sources-root/🟦️.ts` (no shared file, no conflict with CM4q ever), `after: [GP1a]`, installed in GP1/b (backup 1208/GP2/bak-b). Test run in the GP1a overlay: 1 pass.

## Proof status
- Run: cargo workspaces test (single test) green with `.config`; GP1b test green. NOT run: `repo stage test` on the fixed copy end to end and `repo stage typecheck`: from 02:19 `repo stage` fails in overlay build with `land-policy-invalid "/gates/grantWait/deadlineMilliseconds is required"` (a stale loaded land policy schema in the repo process: a peer landing moved the land TS/schema; the failing line 379 of overlay/🟦️.ts no longer exists in live). Not GP1a related. No cargo proof (stage cargo) was attempted: host load 50-75.
- Precheck: GP1a OK before it went into batch; GP1b / GP1c see pre2.


## Proof update (04:3x, 12/08, repo stage works again after the 03:49 seal)
- `repo stage test 1208/GP2/a` land inputs test: 4 pass, 0 fail.
- `repo stage typecheck 1208/GP2/a`: 6 errors, all in files the stage does not touch (caller-source tests, dev playground, build runtime, cargo lock `force` type; the first three are the live reds already named in land-B170631); none in the 7 staged files.
- `repo stage test` of the workspaces cargo test: refused before any test by `process.nativeBuild.image-host-free-insufficient` (host free 9.3 GiB, 16.1 required). The leftover image of that run held my overlay `.cache` (EBUSY); I detached my own disk and removed that overlay's `.cache`. The test itself passed earlier run directly with bun in the GP1a overlay plus `.config` (1 pass), so the fixed behaviour is proven, the repo-stage run of that file is not.
- B021526 has no `DONE GP1a` yet (GP1a was judged out in gate run 4, batch still running at 04:40). The copy in 1208/GP2/a is NOT installed in GP1/a yet; GP1/b is installed (new-file stage). Install steps are above.

---

# GP2: GP1a and GP1b restaged on current live

- Backups: /Users/ueli/semio-wave-sp/1207/GP2/bak-a, bak-b.
- Cause of the conflict: live landed its own overlay declaration, `CARGO_LAND_OVERLAY_VARIABLE_V1` = `SEMIO_LAND_OVERLAY_ROOT` in `🗂️workspaces/🦀️cargo/🟦️.ts`. It is set by the gate (`rust-change/🚦️gate`) and by `stage-run/🦀️cargo`, and read by `cargoManifestRelativeV1`.
- Merge: GP1a now uses live's variable. `SEMIO_CARGO_SOURCES_ROOT` and `rustSourcesEnvironmentV1` are dropped (one mechanism). Admission, the marker check and the early refusal stay on top of live's variable.
- GP1a is now 5 files: cargo workspaces file (merged, base refreshed to live), launcher, texts, and the sources-root vectors, oracle and test. The gate file is dropped from the stage because live already sets the variable. The sources-root vectors, oracle, test and text use the new variable name, and the gate-environment test is removed.
- GP1b is now test-only. The stage-run cargo source is dropped because live sets the variable. The test uses live's variable, and the overlay-door "declares nothing" assertion is removed because live sets it for both doors.
- Precheck: GP1a OK, GP1b OK, GP1c OK. GP1d: chain-conflict overlay@TP1e (another lane, not GP1's own files).
- The train had already picked GP1a into batch B031338 at 03:13.
- Proof of the GP1a tests: see coordination.md.

## Proof (13:5x, 12/07)
`repo stage test .../GP1/a` over sources-root, launcher (main, lane-retry, preparation-root) and rust-change tests: PASSED in 416.6 s. rust-change 24/24, sources-root 5, launcher 12, lane-retry 2, preparation-root 6. Precheck GP1a OK, GP1a at queue head (head.py). GP1b: chain-conflict tests@CM4q, GP1d: overlay@TP1e (not examined).

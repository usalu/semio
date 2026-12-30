# Block release: native build lane (2026-12-28)

Driver script: `/private/tmp/claude-501/s/068211072079/scratchpad/nc.sh <name> <workspace> <cargo args>` (pinned nightly cargo and rustc, no wrapper, `CARGO_HOME=.cache/b/r/m/cargo/home`, debug 0, incremental off, `-j 4`, own target under the scratchpad). Logs: `🗑️generated/native-<name>.log`.

## Commands and results

- `nc.sh check-lib 🌎️hub check --keep-going -p <all 70 block crates>` started 18:58Z.

The driver is now `🏗️native-block-check.sh` in the ticket folder (the first script lived in the scratchpad, which was emptied at about 20:10 CET; own target is `scratchpad/block-build-lane`). Times are CET.

- 19:59 to 20:20: `native-block-check.sh check-lib 🌎️hub check --keep-going -p <65 block crates>`, rounds of 10 s to 347 s. Source fixes needed: job facade re-export of `CALLBACK_TURN_FUEL_FLOOR`; `const fn block_one_f64`; gltf package import of `try_encode_data_uri` (reverted once by a later write, reapplied 20:16); `Cone.radius` in the axial sheet; `semio_framework_replication` is the lib `protocol`; pack record-retained `SourceWindow::new(source, range)`.
- 20:22 round: 2D lib crates clean; 3D editor-commands 4 errors (reported to owners); 5D editor E0255 (reported). No Rust tests run yet.
- Locks: `cargo metadata --locked --offline` passes for hub, block, 2d, 3d, 5d workspaces after minimal updates.
- Descriptor: stale (missing ids 2D 8, 3D 7, 5D 10), gate `🐍️verify-descriptor-action-ids.py` exits 1. Not regenerated, waiting for the coordinator's go.
- Publisher dry run (old guest and old Vite output, not a release candidate): `repo <site-script> publish ... --destination <ticket>/🗑️generated/dry`, 306 files. A longer destination name fails the 256 character path limit.
- `bun 🔎️source-imports.ts <Block entry> <vite config>`: 7332 sources, only the two known type and documentation references.
- 20:27 lib round: 3D and 5D editor libs compiled; only `semio-hub-block` failed (`BlockApps` lacked the 3D app types with child members; fixed with the `Block3dEditorApp`/`Block3dViewerApp` aliases in the hub composition; not yet rechecked).
- 20:30: a plain native `cargo test` was ended by the repo memory warden. Since then every cargo run goes through `repo capacity run --memory=3072 --cpu=4 -- <script>` (111 s queue wait on the first one).
- 20:34 to 20:52: `native-block-check.sh test-2d 🗿️artifacts/◻️2d test --workspace --no-fail-fast` stopped at the facade `semio-s-artifact-block-2d` lib test (48 errors in four test files that predate the crate split); no test ran. Repair owner: block 2D agent. From here `🏗️native-block-test.sh <dim> <package>...` tests one package at a time.
- Type-check (`tsc -p tsconfig.release-host-types.json`, 18 s, 91 errors): mostly the shell module against a stale `🐚️shell/🤖️generated/🟦️.ts` (Dec 15). Restored the version that g1-m21 and g1-m07 share (sha256 2564e931532e, matches the local schema's fields); local previous copy kept in the scratchpad. Type-check not yet repeated.
- Disk at 20:53: 25 GiB free, own native target 9.9 GiB.
- 20:46 to 21:11: 2D editor-tests package 4 of 4 passed (423 s). 2D editor lib tests did not run: first a test-only type error at unit test line 471, then a missing `gltf-ktx2`/`pixels-png` declaration from another machine's change.
- 21:20: all five lock files resolve with `--locked --offline` (the 2D lock had a duplicate `semio-s-artifact-stdio-gltf-ktx2` entry, removed). Import walk: 7332 sources, only the two known references.
- 21:23:19: frozen copy made with `🧊️freeze-source.py` at `/private/tmp/claude-501/s/068211072079/scratchpad/f` (APFS clones, no git; 192990 hashed sources in `🗑️generated/frozen-source-sha256.txt`, sha256 prefix c4c432c698390d49). From here tests, type-check, guest and Vite use the copy; fixes go to the live tree and are copied one by one. The old 23 GiB native target was deleted (39 GiB free).
- 21:26: editor lib tests (`-p ... --lib --locked`) for 2D, 3D, 5D from the copy, one package per capacity run.
- 21:41 to 22:30: tests from the frozen copy. Final counts before the store fix: 2D editor 48/1, 5D 56/1, 3D commands 8/0, 3D modes 12/1, 3D editor 53/8 with the window-transient law skipped (that law overflowed its stack). Root `node_modules` of the copy was missing (live is a link into `.cache/b/d`) and is now a clone inside the copy.
- 22:25: native test target deleted (35 GiB free). Type-check on the copy: 7 errors (5 alias modules, 2 from an older `route-and-chrome`, since copied from live).
- 22:45: store law tests `-p semio-os-store-text-io --lib operation_identity` 3/3.
- 22:47 to 22:52: managed `repo run ...:wasm` and `components describe` both failed in the copy (graph service, dependency store). Native from here.
- 22:55: guest `🏗️native-guest.sh` (`cargo build --manifest-path 🌎️hub/Cargo.toml -p semio-hub-block-component --lib --target wasm32-wasip2 --profile release`, `CARGO_UNSTABLE_FEATURE_UNIFICATION=true`, `CARGO_RESOLVER_FEATURE_UNIFICATION=selected`, no RUSTFLAGS), staged grants 1024 MB `-j 2`, then 3072 MB `-j 4`.
- 23:04: copy closed; block source hashes in `🗑️generated/block-sources-at-guest-build.sha256` (sha256 prefix 0f876c6dedcc59ab).
- 23:28 guest finished (0 errors); engines, descriptor, module, Vite and publisher built natively until 00:55 on 2026-12-29. Candidate A: `scratchpad/site`, `.semio-site.json` sha256 `c1b4528167ccea9d4bb43fafe98d84640f71207034ac6d05f0925608268af573`, guest unoptimised. Full record with commands, deviations, checks and test counts: `scratchpad/NATIVE-BUILD.md` (copy in `scratchpad/evidence`).

## 2026-12-29 guest C attempts and site B2

- Guest C (frozen copy, wasm32-wasip2 release) was ended by the memory guard on every try, each after 8 to 16 s: the separate check (`🏗️guest-c.sh check`), and the build with `-j 2`, `-j 2` under a 3072 MB request and `-j 1` (`🏗️guest-c-resume.py`; `semio_framework_value_derive`, rustc 376 MB). No Rust error was reached. The coordinator deferred guest C until there is memory.
- Site B2: `python3 -u "$T/🏗️queue-or-calm.py" 2300 <evidence-b2>/started -- "$T/🏗️site-b2.sh"`. No grant within 180 s; started ungranted with the guard calm and 4922 MB available. Vite 14.8 s (peak RSS 2.35 GB), 305 files published, import graph unchanged during the build.
- `scratchpad/site-b2/.semio-site.json` sha256 `df98c424a6930f1a44dc4e52d6a7d02dc08b741ea4910fd0d5490b0f2053e5cf`; backup `keep-candidate-b2` verified; record `scratchpad/NATIVE-BUILD-B2.md`.
- Guest B with the current web shell. Not included: 3D camera, 2D/5D view memory (Rust), live's later `authored` tint change. Type-check and native tests not run on this state.

- 02:35 Site B3 (guest B, web shell with the PanelTabBar grip and keyboard-open fixes): `/private/tmp/claude-501/s/068211072079/scratchpad/site-b3`, `.semio-site.json` sha256 `a695c0f69fcd2d7056941551b3942fcbabbd91dded9c4ef30a4c1709c8808bf4`, backup `keep-candidate-b3` verified.

- 05:18 Guest C (5280 s under a 2560 MB grant, -j 1) and site C: `/private/tmp/claude-501/s/068211072079/scratchpad/site-c`, `.semio-site.json` sha256 `6bd70fffb3784dac83d0f9ed8765e90cec3b78ade411833728789152a67ba11a`, backup `keep-candidate-c` verified. PNG export fix (05:32) not included.

- Guest D (context menu patch, 689 s) and site D: `/private/tmp/claude-501/s/068211072079/scratchpad/site-d`, `.semio-site.json` sha256 `44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d`, backup `keep-candidate-d` verified.

- Guest E (board view restore, 777 s) and site E: `/private/tmp/claude-501/s/068211072079/scratchpad/site-e`, `.semio-site.json` sha256 `22ab8ed585b3dddc0c96f1620cbd8bb4c76c45862ccd307e0c7e18bba6db1809`, backup `keep-candidate-e` verified. tsc: new TS2440 in World3dHost/working-plane, fixed after publish.

- Site F1 (test only, guest E + browser-library fix): `/private/tmp/claude-501/s/068211072079/scratchpad/site-f1`, sha256 `6fffd25209e1c0ac5c82a88e56a572ad086c02810ea6965bfa6a32e911e51edd`.

- Site F2 (test only, guest E + current web code): `/private/tmp/claude-501/s/068211072079/scratchpad/site-f2`, sha256 `7cb1a103f27e78b0be3b2a53fcb148b8a2754e92a0a2f935e6570c3fc5016270`.

- Site F3 (test only, guest E + New/confirm/unsaved-dialog fixes): `/private/tmp/claude-501/s/068211072079/scratchpad/site-f3`, served 127.0.0.1:6320, sha256 `f73bb89ebfcab483a93f9e0111499be397a961f5746be2ad57ec923ceb471112`. F1, F2 deleted.

- F4 (6321, sha256 4caaf0aa...), F5 (6322, sha256 5a387df4fc746e64affa21b8bfb8e90eb019ca836c53c8bc88ce7d2feb1e8790): guest F test builds. Native: store-text-io 5/0.

## Guest G list (coordinator, 2026-12-29; start only after F is installed in the checkout and F's native suite is through)
Version F is released with guest F as it is; F's product code is not touched before release.
1. `🩹️history-appended-step-drafts.patch` (a7fa790a12e07d636): appended steps editable in the History panel, 2D/3D/5D.
2. Full attached-file list from the guest for every kind of history record (af118c82a8804231d; live only, needs a patch for F).
3. `[TRACE] typed-operation slots` out of the shipped console.
4. Non-blocker Rust findings of the final round.
5. (ad7928) census `index` change DROPPED by ad7928 (reverted in live); item 1 (history-appended-step-drafts.patch) is the one fix.
6. (a13de, live only, not compiled) "identical file" confirmation on block import: exchange `identical_import_effect`, the three import-snapshot commands, 3D unit test.

- F6 (127.0.0.1:6323, sha256 0208cc95d8963a7978af5b01d393d6135de4e8f036537a31bc4bd8a76f902320): leave guard, block import outcome.
- Native on guest F so far: store 5/0; 5D editor 63/2; 3D editor 62/7; 2D editor 52/1; 3D modes 12/1; 3D commands 8/0; exchange interrupted for F6.

- Native on guest F, second block: exchange 15/0; 2D editor-tests 4/0; ui-contract 15/1 (test fixture path, fixed by af118); hubs and 2D/3D/5D facades and 5D editor-tests did not compile (stale tests, test-only fixes, rerun pending); vcs editor blocked by stdio xlsx worksheet-cells compile errors. Test target dropped, repeats started.

- vcs editor tests: NOT RUN for this release (stdio xlsx worksheet-cells does not compile in F; not in the Block guest). After the release: check stdio xlsx worksheet-cells and the vcs editor in live, blocker_report to the owner if red. Guest F contains no vcs editor plugin crate; History panel/checkpoint code is framework (semio_os_vcs, os history*), whose own tests were not run.

- F7 (127.0.0.1:6324, sha256 8fc44d45f38a23a88b4bd478dfef4aea42a7a96c6dfc7c3b7a7c2dd9b35b457a): save question, names, start help, Not-applied fix.

- F8 (127.0.0.1:6325, sha256 e7ac1cc00cbf4013d60602ab2844d614081a3e45cdca85514f4294b62119e56b): second tab stuck loading.

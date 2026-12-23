# GIS end-to-end status, 2026-12-21/22

## 17:05 The host build was blocked by files that never arrived

- Between 15:53 and 16:43 the MCP host build stopped six times before or while compiling. Five stops were files that other machines created today and that never reached this Mac; edits of existing files did arrive.
- `fleet-heal-missing.py` finds manifests, `mod` lines and includes that point at missing files, asks the fleet for the newest copy and copies only what is absent. `healed-build-detached.sh <log> <script>` runs a build script with it and retries only when a missing file was the reason.
- Cause: the publishing side (`replica-created-files.md`). Six machines, this one included, publish nothing until their replica restarts. **Nothing edited here since 05:48 has reached the fleet.** Restarting may replace 105 paths here with the fleet's version, so it waits until GIS is verified and the changed files are copied aside.
- The sixth stop was a size rule: `semio-plugin-host-guest-runtime` was 188 bytes over its 262144 limit on every machine. The component document codec is now its own crate, `semio-plugin-host-component-codec`, re-exported by `semio-plugin-host` under the same names. Not compiled yet at the time of writing.
- `🎥️view/🦀️.rs` (MCP) named two modules without their path and used an undefined `app`; both corrected with the text g1-m14 already has.

### Checked by reading only
- A Map feature added through MCP is saved and rebuilt on reopen (`map-member-persistence.md`). The smoke now reopens the folder in a second host and expects 153, then 154 positions. Not run yet.
- The six lifecycle test failures are faults in the tests, not in production. Three patches are ready, not applied or compiled.

### Follow-up, not on the GIS path
- The folder save keeps only the parent document. An edit that changes nothing but a member writes nothing and reports success, and an archive stored by another writer can go stale.

## Working
- The live `semio` MCP lists 76 GIS capabilities (Map editor and viewer, Terrain editor, inference, I/O, compose).
- `artifact_create` works for `s.gis.gismap` (31,499 bytes) and `s.gis.gisterrain` (3,138 bytes).
- Disposable smoke (`verify-native-gis-mcp-catalog.mjs --smoke`, log `🗑️generated/gis-smoke-1222b.log`): a fresh server with 29 tools found both kinds. Map and Terrain then passed create, open, snapshot (canonical pair digest) and validate.
- `repo ./📜️script.ts dev mcp build os --model gis` rebuilt and staged the GIS WebAssembly component: 254 units compiled, 794 reused, no failures. The stale Map operation traits of 2026-12-21 04:24 are resolved on current source.
- All 11 light GIS test files pass ([sweep](gis-light-test-sweep-2026-12-21.md)).

## Not yet working
- Editor commands through MCP (`action_invoke`) exceed the document-load wall budget:
  - Map `addFeature`: 5416/5426 units in 210 s.
  - Terrain `setExaggeration`: about 2e9 fuel in one poll.
  - Cause: unoptimised host bookkeeping crates ([analysis](gis-document-load-budget.md)). The fix (opt-level 3 rows) is in source, but the host binary is not yet rebuilt.
- Rebuilding the host (`dev mcp build os`) and GIS2D component passes are refused for compiler image space. The funded compiler child is 12 GiB, and fleet checks keep lane `pacf561` (3.8 GiB) locked. See [home image capacity](home-image-capacity.md); the rebirth is in progress in [compiler child rebirth](compiler-child-rebirth.md).
- Browser verdicts for GIS2D, GIS3D and the signed Hub shell are pending on the same storage limit.

## Fixes made this session
- [Bounded MCP instance discard](mcp-instance-discard-bounded.md): a wedged guest close no longer freezes the server. Not yet compiled.
- [Capacity head-of-line](capacity-head-of-line.md): a blocked head past its wait limit no longer stalls the whole queue. TypeScript tests pass; the Rust mirror is not compiled.
- [Descriptor-emitter lock order](descriptor-emitter-lock-order.md): the emitter singleton is taken before any storage mapping, so two GIS builds can run side by side.
- [Native build storage reclaim ladder](native-build-storage-reclaim.md): reconcile, retire stale runs, reclaim, grow, then refuse with the reasons. Tests pass.
- [Compiler child sizing](home-image-capacity.md): a new child is quoted up to the base size plus 6 GiB.
- [Host poll structural audit](host-poll-structural-cost.md): no quadratic path found; two small edits.
- Smoke harness:
  - [Edit phase](native-gis-edit-smoke.mjs) commits Map addFeature after inference and Terrain setExaggeration, then proves the body changed and still validates.
  - Updated to the `contentStamp` contract; `action_invoke` gets the long timeout.
  - 23 harness tests pass.
- Blockers reported: `g1-m07-558` (capacity head-of-line), `g1-m07-586` (graph service hang).
- Resource recovery:
  - Activity Monitor held 6.4 GB; it was quit.
  - The idle graph service was stopped.
  - The oversized and the one-job cargo test runs were stopped.
  - Three ended component runs were deleted.

## Handoff, 2026-12-22 ~02:15 CET (halted for a Claude Code restart)
- The host build `repo ./📜️script.ts dev mcp build os` is still running in the background (log `🗑️generated/os-mcp-hostbuild-1222b.log`). It started once lane `pacf561` was reclaimed and the image had 8.1 GiB free.
- Next steps:
  1. When the host build finishes, rerun the smoke:
     `bun <ticket>/verify-native-gis-mcp-catalog.mjs <ticket>/🗑️generated "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" --smoke --catalog-target=@semio-tech/s-dev-composition:generate`
     It now includes the Map and Terrain edit phase.
  2. Compile and run the Rust tests for the bounded discard (`-p semio-os-mcp-workspace --lib native_poll::tests`) and the capacity head-yield mirror.
  3. In an idle window, rebirth the compiler child to about 15 GiB:
     `SEMIO_LANGUAGE=en repo ./📜️script.ts repo tools setup all worker`
     ([details](compiler-child-rebirth.md)). Then retry `repo ./📜️script.ts dev playground gis2d react prototype` and the browser acceptance for GIS2D, GIS3D and the Hub.
- The ticket stays open.

## Update 03:25

**Works, checked on the newly built host (published 02:52:57)**
- Map and Terrain: create, open, snapshot, validate.
- Terrain edit `setExaggeration {value: 2}`: succeeds on the live MCP and in the isolated smoke. It takes 80 s in the smoke, which is far too slow for an interactive edit.

**Does not work**
- Map edit `addFeature` and Map inference: both fail while loading the 31 KB document (`BUDGET_EXCEEDED`, 882 to 988 polls in 210 s). Opt-level 3 made the load about twice as fast, not enough. Profile: 48% decoding each poll's output on the host, 43% interpreting the guest. Being worked on in `map-load-pacing.md`.

**Fixed on the way**
- Cargo workspace views were deleted by the cache collector while a build used them: `cargo-view-custody.md`.
- The compiler image rebirth only runs when asked for (`SEMIO_COMPILER_CHILD_REBIRTH`): `compiler-child-rebirth-review.md`. It is not needed for now, the image has 7 GiB free.
- The smoke sent `artifactKind` to `inference_run`, which the tool refuses.

**Compiled for the first time today, not tested**: instance discard bound, maintenance ladder, native receiving. The Rust mirror of the capacity queue change is still uncompiled.

**Open**: GIS2D playground is compiling (`playground-detached.sh gis2d <log>`), then GIS3D, then the Hub shell. No browser check has been done yet.

## Update 05:06

- The first of two GIS2D components is built and staged (235 new units, 0 failures). It contains the new cleanup pump and item grant, so those changes compile for wasm. Their tests have not run, and the speed-up is not measured.
- The second component is compiling. The playground does not serve yet.
- The receiver plan cache was dropped (`map-load-pacing.md`): at most 9 to 13% of host time, and safe only by argument. Sizes and per-poll counts are to be measured first.
- To free image space for the staging step, two unused published `repo` binaries were deleted: `published/0ee28f97e1f3fbc2a164` (Dec 19, prototype) and `published/fc1a1a5f8d67b17b88c7` (Dec 21, release). Both can be rebuilt; the newer release copy `c84591d17e1570e18a69` is kept.
- The staging log lists differences between the committed and the shipped descriptor (`s.stdio.xlsx.mutation.*`). It did not stop the build; whether the committed descriptor must be regenerated is open.

## Update 08:00

- The first GIS2D run failed: the second component ran out of image space by 1 MiB. The compiler image was recreated at 16 GiB ([details](compiler-child-rebirth-review.md)). This erased all compiled units. The setup command used for it also reinstalled the pinned `claude` (2.1.304) and `cursor-agent` command-line tools.
- In the second run both components, `stdio` and `gis`, are built and captured for the browser. The renderer engine is compiling. The playground does not serve yet.
- Two steps then waited for a fixed 4 GiB of free image space with 3.6 to 3.7 GiB free. 33 extracted Windows-only crate sources were deleted from the image's cargo home (their archives are kept, cargo unpacks them again on demand). Reported as a blocker.
- Later the unit collector removed the finished component lane (about 9 GiB). The next component build may have to rebuild units.
- In work: cheaper decoding of poll output on the host (`host-decode-cost.md`), needed for Map edit, Map inference and a fast Terrain edit.

## Update 08:20

- Host decode: repeated planning per nesting level removed (`host-decode-cost.md`). Expected 5 to 13% per poll, not tested.
- Map inference cannot skip the document load by a check in the MCP host: Map has owned members (`drawing`, `value`) that the stale-revision stamp covers, and archive-less documents can have members too (`load-unit-count.md`). An option is a guest call that derives the member data without a load.
- Unverified risk: edits inside the `drawing` or `value` members of an archive-less Map may not be saved by the MCP folder workspace. Needs a test.
- Next for loading: a native count of steps per phase, once the framework sources are free (GIS2D is compiling them).

## Update 11:50: GIS2D passes in the browser

`browser-acceptance.mjs gis2d` against `http://127.0.0.1:53925` (desktop Chrome, WebGPU): exit 0, no console errors.

| Step | Time |
|---|---|
| Shell ready / first tile | 3.1 s / 2.9 s |
| Pan response / zoom response | 533 ms / 224 ms |
| Add feature / undo | 420 ms / 808 ms |
| Basemap vector, image, combined | about 240 ms each |

Fixed on the way:
- The shell did not start (HTTP 500): `ShellHost/🪪️hub-actor` had not been replicated, only its importers. Restored byte for byte from its author's machine g1-m14 (blocker `g1-m07-629`). g1-m02 holds a different, hand-rebuilt version. One of the module's nine tests fails because `store.rekey` from the same work is still missing here.
- `📜️devices.mjs` was out of date in two places: the positions count has its own column, and Add Feature is in the Command panel. It now uses `map-inspection.mjs` and `map-command.mjs`.

Seen once: with other work running, the first frame after a pan missed the 5 s limit. Three later runs passed that step.

Not checked: Firefox, Safari and the touch devices, GIS3D, Hub. Slow edits are specific to the MCP path.

12:00: The other devices were not checked. Firefox, WebKit and Playwright's own Chromium are not installed on this Mac. Pixel 7 and Galaxy Tab S9 can run on the installed Chrome (`GIS_CHROMIUM_CHANNEL=chrome`), but both runs only waited for memory and timed out. The GIS2D playground was stopped to free memory for the Rust tests.

## 15:00 Why every Rust build here was slow

Measured on this Mac, which was about 88 % idle during the builds.

| Cause | Cost | State |
|---|---|---|
| The native Cargo broker never hung up on a question it does not support (`probe` before, `recall` after each compile) | Two waits of 5 s per crate; crates with 0.1-0.3 s of `rustc` time took 9-12 s | Fixed in `🛰️broker/🦀️.rs`; law `an_unsupported_first_frame_is_hung_up_at_once` passes. Takes effect with a new installed `repo` binary. Blocker `g1-m07-631` |
| Units are offered to other fleet machines first | About 6 h of summed unit time lost to failed offers in 9 h (919 queue timeouts, median 14 s; 77 deadlines, median 37 s) | Own runs use `SEMIO_OFFLOAD=never`. Blocker `g1-m07-630` |

- The broker's test crate did not compile before (`🔖️attempt/🧪️tests/🔌️growth.rs` had an old callback type); fixed. Of its 50 laws 13 fail, none on lines changed here: ten on growth queue messages and the wrapper birth, two on admission policy vectors, one on warden state. Not investigated.
- Rust laws are run with `rust-laws-detached.sh <log> <cargo test args>`.

## 14:35 Decode laws

- 167 of 170 pass. The three failures are explained in `host-decode-cost.md`. One is a production fault: an interrupted metadata step of the record matcher panics instead of resuming. A patch is being written and is not applied yet.
- `verify-s-shell-terrain.mjs` and `probe-gis-desktop-edit.mjs` now add features through the Command panel (`map-command.mjs`), as the shell does. Not run against a live shell yet.

## 20:30 update

**Still not verified:** Map edit, Map inference and Terrain edit through a host built from today's sources; GIS3D; the signed Hub shell. No host binary from today exists yet.

Compile state, by crate:

| Change | State |
| --- | --- |
| `semio-plugin-media-artifact` split from document-media | compiled in the 18:45 build |
| `semio-plugin-decl-artifact-codec` split from decl-surface | compiled in the 18:45 build |
| `semio-plugin-host-component-codec` split from guest-runtime | missing dependency on `semio-framework-value` added; the 19:28 build got past it |
| `semio-os-mcp-guest-document-codec` (split by someone else) | called `hub_socket_reactor`, which had moved to a crate that depends on it; both sites now call `DocumentSocketReactor::shared()` directly. Not yet compiled |
| Three lifecycle test patches | applied at 18:46, not compiled |

Why the builds did not finish: builds from live files restart whenever an input changes, and fleet edits arrive every 3 to 9 minutes. `host-snapshot-build-detached.sh` now builds from one immutable snapshot (`repo run … --source=snapshot`).

Files the fleet never delivered are copied in by `fleet-heal-missing.py --watch`, which only ever adds absent files.


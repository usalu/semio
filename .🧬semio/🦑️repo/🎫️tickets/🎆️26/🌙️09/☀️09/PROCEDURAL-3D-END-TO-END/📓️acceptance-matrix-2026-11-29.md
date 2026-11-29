# 🧊️ Procedural 3D acceptance matrix (2026-11-29)

Read-only audit. No source edited, nothing built or compiled, no tree-changing git command run.

Status legend:
- **green**: passed on the latest build that covers the criterion, with no later cited source change.
- **red**: last observed run failed, or the criterion is blocked.
- **unverified-since-source-change**: passed on an earlier build, but the cited source or the build changed afterwards, so the result is not current.

Dating: `play.md` is undated. Its content describes the 2026-11-28 20:18 requester core. Its file mtime is 2026-11-29 02:51.

Newest generated evidence (ticket `🗑️generated`, all 2026-11-29):
- 01:09 `wgpu-current-wire-refusal.log`: Flow label refusal.
- 03:20 / 03:35 BRep and Math cancel probes pass on the isolated 6024 host.
- 03:36 BRep warm matrix (9 examples in one worker).
- 03:52 sealed geometry laws: exit 101 for 6 of 7 suites, `history-index` passes 9/9.
- 05:57 sealed `generation3d-app-laws`: exit 101.
- 06:02 sealed requester stage: 8,395 checksums, 0 newer live versions, core `cdc69245…` (225,359,385 bytes).
- 12:06 companion WGPU log still in `boot.loaded`.
- 12:13 `activate-react-5.log`: waiting for memory capacity; the React journey has not been re-run since 02:51.

Sources changed after the last React evidence (12:11, others' edits, cited in notes): `framework/…/🧱️elements/📚️I18n/🟦️.tsx`, `…/ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`, `…/🧵️instance/🔌️plugin-app-impl/🦀️.rs`, `…/⚙️engine/🦀️.rs` (BRep).

## 1. React lane

| # | Criterion | Status | Latest evidence (note, date) | Gap |
|---|---|---|---|---|
| R1 | Boot: playground boots (`/?plugin=generation3d`) | unverified-since-source-change | `play.md` intermediate run, 20:18 core: five-window roster published, flow painted by WebGPU | No boot on the 06:02 sealed core or on current source |
| R2 | Every window renders working content | red | `play.md` row 1 and `play.md` fresh replay: Edit stays at 4/7 units, 0 meshes. Generate and Viewer rendered only on the intermediate build | Edit preview never draws geometry on any clean replay |
| R3 | All examples load | unverified-since-source-change | `integration-2026-11-28.md` mounted picker: Hexagonal Mushroom Column to Rectangle Wire Preview replaced IDs, page-error check passed | Load without geometry; ticket says eight examples, evidence covers nine rows |
| R4 | All examples switch with live 3D preview | red | Mounted Hexagonal Mushroom Column 4/7, 0 meshes after 601 s (`integration-2026-11-28.md`, `play.md` 2026-11-28/29). Headless BRep capability probe of all 9 examples is green, see G3 | No mounted example produces a live mesh |
| R5 | Hover, bidirectional (graph and viewport) | unverified-since-source-change | None on any current build. `📓️current-acceptance-evidence-audit.md` lists it as required and not yet covered | No evidence at all |
| R6 | Selection (artifact tree to graph node and inspector) | unverified-since-source-change | `play.md` intermediate 6022 row: Column Height selects `height`, inspector shows 6 | Passed before current requester and source changes |
| R7 | Editor action: edit commit (height 6 to 8) | unverified-since-source-change | `play.md` "Older mounted document history": commit 6 to 8 on 6022 intermediate | Requires a working preview first (R4) |
| R8 | Editor action: undo | red | `play.md`: Undo still showed 8 after 45 s. Cancellation replies refused (JSON, not intrinsic Pack), `play.md` "Cancellation replies", `integration-2026-11-28.md` | Source fix (canonical Pack) not validated through the mounted editor |
| R9 | Editor action: redo | red | `play.md`: redo did not start. `integration-2026-11-28.md` controlled replay: `canRedo=true` only after about 137 s | Same as R8 |
| R10 | Generate mode (roster, form, preview) | unverified-since-source-change | `play.md` row 1: roster, form and preview displayed, intermediate build | Preview content not re-run |
| R11 | Viewer mode (mount and preview) | red | `play.md`: viewer mounted at 134 s and painted preview (intermediate). `engine.md`: app switch refuses while evaluation is in flight, up to 12 s quiesce | Switching during evaluation fails while the requester is slow |
| R12 | Role and mode switching (Edit, Generate, Viewer, keyboard) | unverified-since-source-change | `play.md` locale and keyboard row on 6022 (34.5 s pass) and role switch run | Pre-dates the 12:11 I18n and command-bar edits |
| R13 | Localization EN to DE to EN, no unnamed interactive nodes | unverified-since-source-change | `play.md` "Mounted locale and accessibility": passed on 6022 post-fix | Source changed 12:11 (`I18n/🟦️.tsx`) |
| R14 | Render-unit gate: 90 s mesh assertion (Edit) | red | `play.md` row 1: 90 s mesh gate failed | Same as R2 |

## 2. WGPU lane (wasm renderer)

| # | Criterion | Status | Latest evidence (note, date) | Gap |
|---|---|---|---|---|
| W1 | WGPU boot (renderer wasm reaches ready) | red | `wgpu-current-renderer-verification.log` (00:16): probe "blocked-still-booting", pass 0/1. `📓️wgpu-and-activation-files.md` (02:49): first physical attempt "stopped before the shell became interactive" | Blocked at `boot.loaded` |
| W2 | Add Generation (physical click, roster row, geometry on 2 samples) | red | `📓️wgpu-and-activation-files.md` (02:49): no command dispatch and no geometry observed | Never reached |
| W3 | WGPU preview renders geometry | red | No WGPU geometry is recorded in any note or log. Only `wgpu-current-generation/hexagonal-mushroom-column/console.txt` exists, with no `results.json` | Never reached |

## 3. Native app laws (`@semio-tech/s-composition-laws-rs:test-generation3d-app-laws`)

| # | Criterion | Status | Latest evidence (note, date) | Gap |
|---|---|---|---|---|
| N1 | All generation3d app laws pass | red | `🗑️generated/sealed-app-results.log` (05:57): `generation3d-app-laws` exit 101. `📓️app-laws-green-2026-11-27.md` (run 33): E0271 on Generation2dTransient, fixed by `by_value_projection` (run 34 to 36). Run 36: E0271 on Generation3dViewTransient, fixed (`engine.md`). Run 38 killed at viewer link (4096 MB ceiling), viewer split into 3 targets | No run has passed; exit 101 has no per-law log recorded for the sealed run |
| N2 | Viewer laws (three split targets) | unverified-since-source-change | Split into `generation3d-app-laws-viewer`, `-viewer-eval-chain`, `-viewer-preview-eval` (`📓️app-laws-green-2026-11-27.md`, 11-28) | Never executed |
| N3 | Native Session unit and lifetime laws | unverified-since-source-change | `play.md` "Native Session verification": 8 unit, 5 lifetime and cold mesh laws passed on a pinned prototype run (undated) | Tessellation grant fix, output custody and cache settlement changed after that run |
| N4 | Session sealed law set (`recorded-math-resume`, `flow-capacity`, `mesh-transport`, `capture-close`, `brep-tessellation`, `arena-cold`) | red | `sealed-geometry-results.log` (03:52): all six exit 101. `sealed-history-index.log`: 9/9 pass | Per-suite logs for the sealed run not located in T |
| N5 | Sphere transport (3 LODs, binary vs JSON round trip) | red | `play.md`: existing half-size assertion failed by 264 bytes. Focused replay pending | Not re-run |

## 4. Geometry laws

| # | Criterion | Status | Latest evidence (note, date) | Gap |
|---|---|---|---|---|
| G1 | Python SciPy oracle (26 expectations, 9 examples) | green | `📓️geometry-and-app-laws-2026-11-28.md` (11-28), `repo test-file` on g1-m01 | Checks committed fixtures, not runtime output |
| G2 | Per-example TypeScript tests | green | Same note (11-28): 35 tests, 0 failures, 0 skipped | Checks fixtures, not runtime output |
| G3 | Browser BRep meshes for all 9 examples match fixtures (triangles, segments, bounds) | green | `brep-warm-matrix-browser.log` (11-29 03:36): all 9 in one worker, 23 operators. Rectangle Wire perimeter 7, Mesh Workbench volume 1.32 | Capability probe, not the mounted UI |
| G4 | Closed solids: bounds, signed volume, edge closure | green (with caveat) | `integration-2026-11-28.md` table (rebuilt component, 11-29). Mesh vs kernel: sphere-cut 37.811 vs 37.841, sphere-box-fuse 9.690 vs 9.708 | Tolerance is not stated in the note |
| G5 | Box Shell cancellation after other examples | green | `integration-2026-11-28.md` 11-29 rebuilt component: hexagonal 6 to 8 both 20 triangles, volumes 3.897114 and 5.196152 | Source fix (selector detach) validated only in the 11-29 build |
| G6 | BRep and Math cancel reply (intrinsic Pack) | green | `math-protocol-browser-result.log` and `brep-protocol-browser-result.log` ("passed", 03:20 and 03:35), isolated 6024 host | Mounted undo (R8) still red |
| G7 | Extension round trip (Rectangle Wire 19 requests at 256 units, 2 at 4096) | green | `integration-2026-11-28.md` (11-28) | Measured on the 20:18 build |

## 5. WGPU lane: build, serve, probe, failure

### Build

| Step | Command or script (in ticket T) | Output |
|---|---|---|
| Renderer wasm | `wgpu-native-wasm-build.sh`: `repo cargo --store=shared --configuration=prototype --parallelism=2 -- build -p semio-renderer-wgpu-component --target wasm32-unknown-unknown`, then `wasm-bindgen --target web --out-name semio-renderer-wgpu-component` into `.cache/g3d-native/wasm-dev` | Build log in `🗑️generated`. Replay helper: `build-wgpu-native.py` (replays captured cargo argv, jobs arg) |
| Procedural component (browser package) | `wgpu-native-components.sh`: `native-launch.ts` driver with `component --manifest …/🌀️procedural/🧩️component/📦️packages/🦀️rust/Cargo.toml` | Staged packages; receipts bind descriptor bytes |
| Generate and activate | `wgpu-native-generate.ts`, `wgpu-native-activate.ts` (present, not run in this audit) | `wgpu-staged/`, `wgpu-staged.log` |
| Cargo checks | `wgpu-check.sh <check\|test> <crate>`, `wgpu-frame-job-test.sh`, `wgpu-tests-chain*.sh` | `🗑️generated/wgpu-<mode>-<crate>.txt`, `wgpu-summary.txt` (no summary lines present) |

### Serve

- Fallback (6118): `serve-generation3d-wgpu-native.sh`, which runs `serve-generation3d-wgpu-native.ts` with `S_OS_PORT=6118` and `S_G3D_WASM=.cache/g3d-native/wasm-dev`. Output: `🗑️generated/wgpu-native-serve.txt`. Also `📜️serve-generation3d-wgpu.sh` (repo-run variant, 6118).
- Companion (6119): serves the current bundles and bindings. Its launcher is not recorded in T. Log: `🗑️generated/wgpu-candidate-companion.log` (last state: `boot.loaded`, 12:06).
- Source: `serve-generation3d-wgpu-native.ts` (00:21), `installed-procedural-vite.ts` (01:44).

### Probe

- `wgpu-current-renderer-probe.ts` (origin 6119, flag `--verify-only`): wasm-bindgen, then `wgpu-component-wire-proof.mjs --require-current`, then `🐍️wgpu-add-generation-probe.mjs` (settle 60 s, after 150 s), then `wgpu-example-matrix-probe.mjs` (hexagonal and rectangle wire).
- `🐍️wgpu-add-generation-probe.mjs` (origin 6118 by default): `SEMIO_PROBE_EXAMPLES=… SEMIO_PROBE_OUT=… bun 🐍️wgpu-add-generation-probe.mjs`.
- `wgpu-receipt-probe.mjs` (6118): boot and receipt trap.
- `wgpu-component-wire-proof.mjs`: manifest and receipt parity. It checks Flow, Procedural, BRep and Math routes.

### Last observed failures

1. `📓️wgpu-and-activation-files.md` (02:49): first physical Add Generation attempt stopped before the shell became interactive.
2. `🗑️generated/wgpu-current-wire-refusal.log` (01:09): `error: flow manifest label must be a localized label` at `parseLocalizedLabelV1` (`wgpu-component-wire-proof.mjs:30`).
3. `🗑️generated/wgpu-current-renderer-verification.log` (00:16): `blocked-still-booting targets=0 delivered=null`, then `Repository command exited 1`.
4. `🗑️generated/wgpu-candidate-replay.log` (05:31): "Timed out waiting for the current receipt-bearing component packages".

### Suspected root cause

- Stale Flow artifact. `📓️wgpu-current-component-admission.md`: the shared prototype package and its staged copy serve the old Flow descriptor (string label, component SHA `e38448a0…`). The Rust manifest reader and `parseLocalizedLabelV1` (`🧰️framework/🔨️modules/🛂️manifest/🏷️localized-labels/🟦️.ts`) require the localized label object. BRep and Math descriptors on default routes also carry string labels.
- Source fix exists but is not staged. The localized-label parser, the regression, and the frame Source close-ordering fix (`📓️wgpu-browser-receipt-and-boot.md`) are in source. The fresh Flow, BRep and Math strict stages were still waiting at 05:31 (`wgpu-candidate-replay.log`).
- Boot waits on receipts. The renderer waits for receipt-bearing Flow, BRep and Math packages. Until they exist, the probe sees `blocked-still-booting` with no delivery.
- Mask. Earlier, a failed cleanup close hid the real plugin-parse error and produced a generic boot timeout. This is fixed in source, so the true error should now surface.

## 6. Source changes recorded as "in source, not yet built or verified"

| # | Change (path or unit) | Recorded in | State |
|---|---|---|---|
| S1 | Requester clock stride in `should_yield` / `consume_fuel`; `StepContext` loan stride; tool-run member stride | `📓️requester-turn-performance-2026-11-28.md`, `engine.md` | Uncompiled on 11-28 17:00. Sealed requester 06:02 may include it. No mounted measurement recorded |
| S2 | Typed-operation 8 ms slice (`TYPED_OPERATION_SLICE_MS`) in `plugin_continue_typed_operations` | `📓️requester-fuel-volume-2026-11-28.md`, `status-2026-11-28.md` | Same as S1 |
| S3 | Requester pinned branch futures (`requester-pinned-frame-law.rs`), 4096 initial and resume encoders | `engine.md` "Pinned requester continuations" | Build 4 pending. No browser run on that build |
| S4 | Shared neural-cache constructor (`play.md` "Repeated Math admission") and the command-bar resolver fix (`…/🔸️command/🟦️.tsx`) | `play.md` | Browser-checked on 6022 only; command-bar file changed 12:11 |
| S5 | Session tessellation grant fix, output custody, cache settlement (Session `🧰️`/`🧬️schema/⏱️tessellation/🎟️owners.json`) | `play.md` "Tessellation grant fix", "Tessellation output custody audit" | Native law pending; sealed geometry laws exit 101 (N4) |
| S6 | Session source split (operator registration, native invoke, mesh export packages) | `engine.md`, `integration-2026-11-28.md` | Built in sealed run; `history-index` 9/9 pass; other suites red (N4) |
| S7 | `by_value_projection` on `Generation2dTransient` and `Generation3dTransient`; viewer test binary split into 3 | `📓️app-laws-green-2026-11-27.md` | Not built to green (N1) |
| S8 | Sphere transport certified constructor | `play.md` "Native Session verification" | Half-size assertion red (N5) |
| S9 | WGPU localized-label parser, frame Source close-ordering | `📓️wgpu-browser-receipt-and-boot.md` | JS tests pass. Live staged packages not re-run |
| S10 | WGPU presented-media 256-unit loan collector | `📓️wgpu-presented-media-slice.md` | Two standalone Rust tests pass. Full native media regression not run. No same-frame cancellation law (`📓️wgpu-presenter-media-cancellation-audit.md`) |
| S11 | Flow host 4096-unit first request | `integration-2026-11-28.md` | Mounted replay pending |
| S12 | Named World3d host group and I18n content hosts (`World3dHost/🟦️.tsx`, `I18n/🟦️.tsx`) | `play.md` "Mounted locale and accessibility" | Passed on 6022 before a 12:11 source edit to I18n |

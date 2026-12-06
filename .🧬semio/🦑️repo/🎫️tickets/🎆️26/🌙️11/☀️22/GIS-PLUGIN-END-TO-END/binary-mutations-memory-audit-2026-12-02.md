# Binary Mutations Native Release Memory Audit

Read-only audit. No Cargo commands, tests, process changes or build restarts. The active 4096 MB retry is owned by the parent.

The capture records the warden cancelling PID 60094 at 2949 MB against a 2048 MB grant under critically short host memory; Cargo then correctly failed the Hub build. The rustc invocation in the same log is a native release library compile (`opt-level=3`, linker-plugin LTO), not a WASM/prototype test. `diff -qr` of the complete Binary `raw/any` subtree between `.cache/s/2717bb3d7e17` and live tree reported no differences at this check. Shared framework dependencies, compiler/tool configuration and other sources were not proven identical.

The unit is more than mutation functions: `🧬️schema/🧬️mutations/📦️packages/🦀️rust/🦀️.rs` mounts mutation schema and binary/text IO together with Binary editor, modes, main window, viewer modes/windows, and `BinaryEditorApps` dispatch through `VcsArtifactApp<EditorApp<BinaryEditor>>`. The mount root has 148 lines, the editor file 504 and mutation component 82; these counts do not measure macro expansion, monomorphization, memory or full closure. Thus the package label understates its responsibility and an editor/dispatch versus mutation/IO carve is a plausible structural remedy, not a proven precise peak culprit. Validate boundaries, ownership, native and WASM builds and behavior before asserting a reduction.

Existing policy (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json:181,804`) marks this crate `split-families` only for `wasm32-wasip2` (1597 MB measured, 1757 budget) and `wasm32-unknown-unknown` (2331/2565). The prior `SOURCING-END-TO-END/warden-stdio-kill-2026-11-28.md` reports a WASI prototype run with 1094 MB sampled RSS and 1597 MB warden accounting under a bounded compiler frontend; it is not comparable evidence for native release LTO. No fresh native release completed peak was established here: 2949 MB is a cancelled sample, not the eventual peak.

Fastest supported immediate input is the already queued 4096 MB owner retry, allowing admission to wait for actual headroom and reusing its release lane. This is not a guarantee of success or an upper bound on the unit: verify the retry's actual per-unit grant, warden/host conditions, completion and observed peak. Do not infer safety from the WASM carving budget or disable the watchdog. A long-term fix should assign mutation/IO and editor/dispatch to genuine separate owners, then measure each in the same native release target/profile with safety headroom and retain behavior tests. A single observed killed peak does not justify fabricating a completed native carving measurement.

## Later native observations and fleet eligibility

The later trusted release in `🗑️generated/supervisor-1796376261960-5419-hub.log:22403–22437` grew this unit from 4608 to 5832 and then 6120 MB and emitted a compiler-artifact for cut 6bb621fe7f1b. Another retained release log `supervisor-1796359518223-37696-hub.log:88817–88861` grew it to 6312 MB and emitted an artifact. Those are grants and successful artifact observations, not per-unit measured peak or proof for the current cut. The current log `supervisor-1796390850360-25445-hub.log:31522` reports a 5839 MB forecast and a 2767 MB growth request from a 3072 MB grant. The native release profile schema contains no Binary mutations package codegen override. Existing WASM carve measurements and a killed sample do not validate native release tuning; the proposed ownership split remains unmeasured.

Managed distribute can offer an eligible ordinary library, but the current unit has no documented successful offload. In `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🗺️paths/🟦️.ts:244–267`, a workspace-reading mutation derive needs prior exact recorded reads or a depfile; otherwise the planner declines it until a local compile establishes inputs. Even with that proof, mappings, compatible worker and capacity must pass. A successful artifact on a different cut and ready fleet workers do not establish this current unit is portable; the observed local growth request does not prove a remote run. Leave managed custody and capacity checks in force and compare measured same-profile peak before any targeted codegen or ownership change.

## Candidate owned editor split (read-only)

The smallest acyclic boundary is the Binary editor, not the individual mutation leaves. The mutation package root mounts BinaryMutation, its three mutually referencing leaves and both OpText/OpBinary implementations alongside editor and dispatch. The editor imports the mutation type, snapshot, mutation leaf, edit-rule snapshot and document schema; the mutation and codec sources do not import the editor. Each leaf implements MutationKind and ColdMutationKind parameterized by BinaryMutation, so moving just a leaf independently would require altering trait/type ownership or inventing a cycle.

Introduce an editor-owned Rust package at the existing ✏️editor domain, depending on the existing mutation and snapshot packages, and move the editor module tree and BinaryEditorApp/BinaryEditorApps dispatch into that compilation unit. Keep BinaryMutation and both protocol implementations together in their current owner to preserve Rust orphan-rule ownership, authored encoding and receiving behavior. The raw io-registry root imports BinaryEditorApp/BinaryEditorApps, and raw mirror plus artifact root currently reexport the editor from the mutation package; update those exact composition owners to reference the new package. Preserve public artifact paths through the existing composition surfaces, not a backwards-compatibility shim. Viewer mode/window currently lives in the mutation package too; a separately owned viewer is possible but is not necessary for this first split and should only be included if its boundary and tests are handled.

The binary artifact package script explicitly enumerates test packages and must include the editor package. Ensure the editor source unit tests and history_edit_acceptance_law remain mounted in its new owner, and run existing mutation inversion, binary/text operation round-trip and grammar/protocol tests plus editor/window/history laws, original receiving receipt and native/WASM package routes. Update actual Cargo workspace dependency closure and locks through repository tooling. Compare same-target same-profile successful compiled peaks for each new unit; the cancelled 3847 MiB is not a completed peak and no memory reduction is established from source shape alone. Rust generic monomorphization and LTO can shift cost into the editor or registry; monitor those units too.

This remains a multi-owner package/manifest/test-routing change, not a one-line module split. No product files were edited and no Cargo build was started.

## Lock consumers under stdio and Hub

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/Cargo.lock`
- `🌎️hub/Cargo.lock`

## Implemented editor boundary

The Binary editor/dispatch now has its own semio-s-artifact-stdio-binary-editor package. The mutation enum, all leaves, binary/text codecs and the existing viewer mode remain in their original owner. Raw registry, artifact composition, workspace membership and package test list reference the new package. Editor fixture and history acceptance paths were adjusted so they resolve to the original locations from the new manifest.

The language-neutral package-boundary fixture is independently checked with Ajv and SQLite. Its focused Bun law passed 1 test / 20 assertions. Repository test-file dry runs select the new editor crate for editor and window laws and the existing mutation crate for mutation laws. The editor manifest paths resolve. Cargo lock reconciliation and actual native and WASM compilation/tests are owned by the parent and remain outstanding; no claim of compile-memory improvement can yet be made.

## Editor native dispatch diagnostic

The frozen prototype source at `/Users/ueli/.l/3f08/s/repo-2/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` lacked `pub use semio_framework` in `plugin_app_close_prelude`; live now includes it. The editor already imports that prelude by glob, so the live upstream source supplies the macro binding without a package or lock change. A provisional redundant explicit import was removed. Actual recompilation remains pending.


## Binary Editor WASI Prototype Follow-up

The active GIS2D cut ba6c481cd544 reports binary-editor wasm32-wasip2 prototype+lto-off+cgu-16 library peak 1662 MB, above the 1536 MB 16g library budget; the driver continues beyond that warning. The earlier standalone-gis2d-20261205T050043826Z.log reports the exact same unit, target and profile at 1643 MB, followed by progress from 719 to 720 and then 726 units. The cuts differ; these are two reported peaks, not controlled repeat measurements, and neither warning establishes a failed compile. Native opt-3 Hub artifact receipts for this crate are separate target/profile evidence and do not quantify WASI peak.

The editor is already an independent Rust owner. Its root owns BinaryEditorApps dispatch and mounts editor, edit mode and main window while importing mutation and snapshot owners. The earlier proposal to move the editor out of mutations has therefore already been applied; repeating that carve is not an actionable fix. A measured next step is to retain this run’s completed unit observation and compare the same exact source cut/profile/host class against a properly admitted cold rebuild when otherwise warranted, including phase/codegen peak attribution before selecting a further natural editor/window split. Preserve editor dispatch, retained commands and codec behavior under existing tests; do not treat a 126 MB over-budget warning as a demonstrated crash or claim an unmeasured split will reduce RSS. No build was started by this audit.

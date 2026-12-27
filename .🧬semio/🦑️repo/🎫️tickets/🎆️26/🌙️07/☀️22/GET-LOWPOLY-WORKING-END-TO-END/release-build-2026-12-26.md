# Lowpoly Release Build, 26 December 2026

The current declared release entry is `semio-hub-lowpoly-component:build-lowpoly-site`, generated from component Cargo metadata. Its graph depends on `@semio-tech/framework-os-dev:build-lowpoly-react`. Release output is `.cache/b/p/m/vite/release/<sha256(os-dev:lowpoly:react) first 16 hex>/out`.

Current sealed graph project query refused because its Rust partition image is missing. A dry run of the component site target exceeded the MCP 300-second timeout during planning; no result or artifact is claimed. Two earlier guessed framework targets were rejected as unknown. The canonical release build is running through repo CLI session 41119, initially capturing a consistent source snapshot. It has not yet produced a build result.

The older ticket site script uses a frozen source copy and the existing artifacts date from 25 December; they do not prove the current shared source build. No Pages checkout changes were made.

The canonical release CLI entered graph admission after 184 seconds in memory queue, then was cancelled with exit 130 while scanning the admission memo so the coordinator could prioritize the direct managed Cargo build. No Lowpoly compile started from that CLI. The older `claude-pane-publish.ts` is explicitly a debug helper and hardcodes prototype and synthetic provenance; it is not evidence of a release receipt. The coordinator owns the current no-graph managed Cargo request and staged publisher.

## Current JavaScript and Diagnostic Site

Graph-independent live-source Vite build ran through `repo tools exec bun`, prototype mode with explicit `--minify esbuild`; 2,461 modules transformed and build exited 0. The diagnostic renderer is 7,238,180 bytes; the subsequent build after the paint routing change exited 0 with a 7,238,220-byte renderer. These builds used the prior prototype components and therefore are not current-source full release artifacts. The first live attempt needed a matching `infinite:fonts` receipt and missing Canvas assets: the prototype font bytes matched the existing receipt by SHA-256, and the Canvas staging input was rebuilt from current source by the existing ticket asset script.

The diagnostic bundle was explicitly paired with the previously browser-tested cached component. The owning site publisher packed 205 files (114,395,710 bytes) into ticket `🗑️generated/diagnostic-site`; it is distinct from the pending candidate. Post-paint JS output is `🗑️generated/candidate-js`, which still contains an earlier component.

Release-mode session projection and Canvas asset staging were prepared. A release Vite probe refused before transformation because the canonical release Lowpoly component receipt is absent; the component materialization and release font/surface/flow prerequisites remain outstanding. The helper `lowpoly-materialize.ts` uses the owning transpiler and descriptor probe and deliberately does not generate a fabricated receipt. It was syntax-checked, but has not been run on a newly compiled component.

## Release Prerequisite Owners

`semio-hub-lowpoly-component:build-lowpoly-site` delegates to `@semio-tech/framework-os-dev:build-lowpoly-react`; the latter declares the session, browser support, `semio-os-infinite:fonts`, Canvas runtime assets, Flow browser package, selected Surface engine, component and assets. The release font target is `semio-os-infinite:fonts`; it depends on `semio-framework-canvas-font-assets:build` and runs the published `pack-typst-font-assets` executable, validates its output and publishes `infinite:fonts`. No release font or corresponding source seed is present, and no new native font build was started while Lowpoly compilation has priority. The declared Surface producer is `@semio-tech/framework-surface-rs:wasm`; Flow browser package producer is `semio-framework-os-flow-browser-package:wasm`. Both are generated wasm products and were absent from the release store in this inspection. The Lowpoly site declares Surface; Flow omission is decided by the production engine selection, though the generated build target also declares its wasm prerequisite.

A profile-correct Vite config reads and validates the component receipt before transformation. The direct Cargo capture alone is not a browser component publication: the canonical driver computes source and provenance digests from observed units and the descriptor, and materializes a matching release receipt and owned browser product. Substituting prototype output or making up those fields would not establish that contract.

## Cargo Artifact Preservation and Lane Failure

`repo cargo --help` documents `--capture=<file>` for the completed Cargo report and `--hold` to print a JSON line and retain lane/store after the child exits until nonterminal standard input closes. Copy and hash the successful wasm while the holder remains alive. The hold retains bytes; it does not itself mint the browser materialization receipt.

The managed release run `20261226T133551725Z-2171-amwz76` failed before compilation completed. Its log shows the jobserver FIFO and Cargo fingerprint output both disappeared below `.cache/b/r/m/u/l/p85f3f`. The lane collector code checks a live marker, restart hold, Cargo lock and open-path/cwd census before removing a lane. These observations do not establish which process removed the paths or whether a collector race occurred. No Cargo or cache GC command was started on this delivery track.

## Fleet Prerequisite Requests

Remote cache reports configured read/write and authorized, but generic fleet `run` has no direct product-adoption declaration; task/unit-cache restoration into the local products store remains unproven. Three release owner requests were submitted with `SEMIO_FLEET_RUN_FALLBACK=off`: font session 26156, Surface 96842 and Flow 75163. The first chosen worker declined for headroom and the scheduler continues placement. No remote execution or local product restoration is claimed.

Font and Flow fleet requests were accepted on g1-m02. Flow captured source digest `sha256:5323d8f9a393` and entered project graph planning; font remained in snapshot preparation. Surface remains in scheduler placement. Remote completion and restoration remain pending. The diagnostic site’s longest absolute path is 235 Unicode code points.

The exact receipt owner is plugin `🖨️describe/🏭️fresh-component/🟦️.ts`: `captureFreshComponentInputs` verifies emitted semantic pair and identity against the committed pair; `freshComponentReceiptV1` derives the receipt from actual component/descriptor hashes and decoded Cargo provenance plus repository/build/Cargo-home roots. A bare wasm or capture summary is not enough.

Surface fleet request 96842 terminated exit 2 after placement wait: content store answered HTTP 503; no Surface target execution. Font and Flow requests remained accepted on g1-m02 emitting preparation heartbeats at ~13 minutes, with no new target result. Blocker g1-m11-863 records the Surface refusal. The remote generic task output restoration is still unproven.

The coordinator confirmed by dry run that `repo components describe lowpoly --profile release --facet browser` delegates to `workspace:components`; `describeComponentsV1` invokes browser SupportScript and the warm component driver with `describeMode: write`. This is the sanctioned next adoption route once matching native units are available; it may update the committed descriptor pair. The g1-m16 exact Cargo request separately exited 2 before worker execution after a 60-second content check timeout.

The requested one-shot whole-site fleet target on g1-m16 (`SEMIO_FLEET_RUN_FALLBACK=off`, session 78219) timed out after 60 seconds during content check before worker execution. It was cancelled exit 130 as instructed; no fallback or retry was started.

The g1-m02 prerequisite runs continued to emit preparation heartbeats past 16 minutes without a new target result. The host prototype native-transpile binary is present; its release-mode equivalent is absent.

Terminal fleet state supersedes earlier pending entries: font session 26156 ended exit 2 after approximately 31 minutes, content store HTTP 503; no target-body result. Flow session 75163 stayed in worker preparation beyond 33 minutes and was cancelled on coordinator instruction, exit 130. Surface ended exit 2 with HTTP 503, and whole-site request was cancelled after its content-check timeout. No release prerequisites were restored by these calls.

## Read-only Surface and Cargo Adoption Follow-up

Direct `repo 🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/📜️script.ts --help` exited 1 before command routing: `Original parent Script process invocation required`. The declared `@semio-tech/framework-surface-rs:wasm` target calls `WasmScript`, which uses the admitted browser Wasm provider and its issued control; no existing graph-independent public invocation of that script was identified. A correct new route would need to issue the genuine original invocation and storage/compiler authority, invoke the existing owner, and retain its produced-package test and publication boundary; simply calling the TypeScript file or copying bytes would not do so.

The successful `🗑️generated/component-fixed-io.json` records status 0 and 1,029 compiler units. Its accompanying provenance receipt identifies a Lowpoly cdylib artifact with SHA-256 `780e0c50d6fca4e441dbafc9661ea1a51d42202faf03d1f7e152950d17261f5a`; the 132,196,198-byte `guest.wasm` hashes identically. This proves byte identity with that receipt, not a browser publication or freshness against subsequent edits.

The existing public `components describe` has no standalone capture input; it invokes the warm browser component driver with its own issued invocation and compilation. `produceFreshComponentV1` similarly runs its own fresh closure and checks actual model, descriptor, emitter and compiler observations. Its `withNativeBuildCompilationTaskV1` consumes a live in-process branded token held by the native driver; a serialized successful Cargo receipt alone is not that live token. No existing public adoption route from this finished standalone capture was found. Supporting one would require an owned ingress that authenticates and retains the actual compilation/provenance and source identity, binds the captured artifact and verified semantic descriptor, and runs the existing materialization, probe and product publication under issued storage/control authority. No bypass or receipt synthesis was performed.

At 18:47 UTC the original lane artifact and the generated copy were both absent (ENOENT); only the standalone capture and receipt remained. A read-only local CAS lookup found no direct object at that SHA-256. The official component owner continues through its own release descriptor compilation.

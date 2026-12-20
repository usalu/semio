# WGPU Acceptance Route

This is a non-executed route. No service or probe has been started.

After the native installer and snapshot activation prerequisites complete, inspect the actual captured lane with:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/pin-preflight.mjs' '<issued-lane-root>'
```

The generated prototype targets are `@semio-tech/framework-os-dev:prepare-shooting-wgpu-prototype`, `activate-shooting-wgpu-prototype` and `serve-shooting-wgpu-prototype`. The WGPU serve target depends on activation, which depends on preparation. Preparation names `@semio-tech/plugin-registry:session-shooting`, browser support, infinite fonts, WGPU Wasm and its browser/frame/renderer boot producers, and the Shooting hub component. The registry session in turn depends on `@semio-tech/s-dev-composition:generate`.

The declared WGPU port is 6119. First inspect `repo serve list --json` and establish whether an existing listener belongs to the intended service; do not reuse an unrelated occupant. A normal supervisor launch is:

```sh
SEMIO_LANGUAGE=en repo serve start @semio-tech/framework-os-dev:serve-shooting-wgpu-prototype --name=shooting-wgpu-accept --first-log-timeout=7200 --ready-pattern='WGPU browser ready:' --json
repo serve status shooting-wgpu-accept --json
repo serve logs shooting-wgpu-accept --tail=80
```

Poll status until the supervisor reports a ready address or a terminal failure. The first-log timeout also sets the supervisor's ready deadline in the current implementation; 7200 seconds allows the known long graph admission. The Vite listener uses `strictPort: true`, so a conflicting process is an error rather than an alternate port. Retain the actual supervisor record, listener URL, log and activation receipt; do not assume port 6119 is free merely from the configured value. Stop only this owned service through `repo serve stop shooting-wgpu-accept --json` after the probes.

`repo serve start` constructs a fresh public `repo --repo <workspace> run <target> --output=stream` and forwards words after `--` to the target, not to the run source selector. It does not expose a run-level `--source=snapshot` option. The generated serve target has no `executionSource` declaration; the default run source policy is digest/live, so the supervised run uses its selected live workspace and resolves its own fresh graph and catalog producer. A prior snapshot activation alone does not establish that the generated catalog exists in the live workspace. Allow the declared session/catalog dependency to run or restore with a verified receipt in that actual workspace; do not substitute a stale snapshot catalog or assume the earlier React graph covers WGPU. The held-source-cut route currently refuses the Shooting variant: its request schema does not admit shooting for either React or WGPU. It is not a way to pass snapshot options through `repo serve start`.

Once the ready record and actual provenance are verified, set the probe to the recorded address, for example:

```sh
SEMIO_WGPU_PROBE_URL='<actual-ready-address>' repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/browser-wgpu-probe.mjs'
```

The probe selects the Shooting base-icon example, checks the WGPU ready beacon and accessibility bridge, saves and reloads the document, edits projection, framing and drawing controls, checks the resulting canvas pixels and exported SVG through Sharp, and rejects uncaught page errors. It writes temporary evidence under the ticket generated directory. The current WGPU probe does not itself verify the served source root; establish that from the actual supervisor, target graph and activation receipt before treating a pass as provenance evidence. The React cancellation probe instead requires `SEMIO_PROBE_URL` and `SEMIO_PROBE_SOURCE_ROOT` to be set to its actual held service URL and source root; use it only against the React service.

## React Source-Cut Alternative

`repo ./📜️script.ts dev playground shooting react prototype --source-cut` is currently refused before work: Shooting is absent from the source-cut variant enum. The fleet native invocation was tested and exited 1 with the usage error. If the schema and implementation are extended and verified, the general source-cut parent first generates the live catalog and generated prerequisites, prepares Cargo, captures and holds a content-addressed checkout cut, seals selected component proof, builds the selected React engines, support and components, publishes the prepared activation, then runs the received-cut React server as an owned child. The general path combines activation and serving in one invocation and does not require the separate Nx activation then serve sequence. It does not by itself prove the generated Nx activation target executed or unchanged-input reactivation. The bootstrap control has no fixed task timeout; cancellation is propagated to the owned child and controls.

The React path does not immediately print the source root: its capture supplies a progress checker but no event sink, and only the WGPU path emits the prepared renderer/source record. The cut is a checkout generation under `/Users/ueli/.l/3f08/c/<id>`, with `.snapshot.json` and `.snapshot.rows`; it is not the root-snapshot lane with an adjacent `.execution.json`. Therefore `pin-preflight.mjs` cannot be used unchanged. The owner calls `requireCheckoutSnapshotRootV1` and holds the cut for the body lifetime. Once the actual held generation is correlated with the owned child, that helper and `readCheckoutSnapshotRowsV1` provide its receipt and per-file hashes for targeted checks. The serving overlay is distinct from the captured source root. Obtain its actual issued child and delivered Vite `/@fs/` origin before setting `SEMIO_PROBE_SOURCE_ROOT` and running the cancellation probe; do not guess from the newest cache directory. Catalog generation and preliminary work take place before the cut exists, so a post-capture inspection cannot preflight those earlier steps. `repo serve start` accepts a project target and does not directly supervise this dev subcommand.

The ticket input `cut-preflight.mjs` accepts explicit `--cut <source-root> --holder-pid <pid>`; it never selects the newest generation. It checks the origin and receipt with `requireCheckoutSnapshotRootV1`, reads its rows with `readCheckoutSnapshotRowsV1`, requires the supplied live PID's holder record, compares the required source and twelve scheduler input hashes to those rows, and reports live drift. Supplying all of `--overlay <execution-root> --entry-url <observed-Vite-entry-response>` and `--origin <actual-service-origin>` also checks the copied receipt, target source bytes, generated catalog files and exact delivered `/@fs/` coordinate. A live PID plus holder record alone does not prove which command issued it: correlate with the actual owned child and its service record. A missing or mismatched coordinate produces `match:false` and exit 1. Its bogus-cut negative path has been verified; no actual cut, service or browser has been launched by this audit.

## Source-Cut Admission Update

Shooting was added to the closed fresh and digest-resumed source-cut request variants, the WGPU source-cut variant set, and the prepared React engine roster. The latter resolves the existing surface, editor and node-graph Cargo producers. The neutral request and renderer fixtures, Ajv schema oracle and SQLite renderer oracle passed 2 focused tests with 214 assertions; an existing stale Layout fixture was updated to match its already-admitted retained React route. Unknown variants remain refused.

The documented fleet-native launcher `repo --language=en ./📜️script.ts dev playground shooting react prototype --source-cut` then passed admission and generated the live catalog (75 plugins, 158 playgrounds). It exited 1 before cut capture because `🌎️hub/🏗️bootstrap/🛣️routes/📦️packages/🦀️rust/Cargo.toml` contains duplicate `semio-hub-admin-routes` dependency keys. No service or browser probe ran.

The second identical hub-routes dependency line was removed without moving other rows. The complete manifest then parsed successfully with both Python `tomllib` and `Bun.TOML.parse`. The real source-cut dev route must be retried after the concurrent workspace manifest audit; no successful source cut or browser is claimed.


## Held React Surface Result

The owned React source-cut run for digest `26fc96031d478f17d139138fe1d892479cee9c0a4335bb78e28aa5642ddcf083` completed the surface Wasm prototype build in 37m 05s. wasm-pack reported the generated package at `/Users/ueli/.l/3f08/x/p-16c1dec9/m/cargo/prototype/captures/wasm-package-OHqfZp`. The generated browser-owner test suite ran and individual passing cases were visible; the terminal output was truncated before its totals could be retained, so no exact total is asserted here. The original process continued to the next held-source stage.

The same run then failed in the editor Wasm stage with exit 1: macOS `dlopen` refused the generated `serde_derive` proc-macro dylib because `system is shutting down`. Cargo reported `semio-framework-editor-component` at `✍️editor/🧩️component/🦀️.rs:3`; no browser server was reached. This does not establish a source defect. The source cut holder has exited; digest replay is supported only while the snapshot remains present and can be verified and reheld.


## Current Owned WGPU Source-Cut Route (Supersedes Earlier Admission Claims)

Current request schema admits Shooting WGPU prototype with a fresh cut or a full 64-hex digest. The owned source-cut invocation builds its WGPU-specific inputs and serves as its own held child:

```sh
repo --language=en ./📜️script.ts dev playground shooting wgpu prototype --source-cut
repo --language=en ./📜️script.ts dev playground shooting wgpu prototype --source-cut=<React-cut-digest>
```

Use the second only when the exact React cut remains present and can be verified and reheld. The retained path opens that digest, checks the captured catalog and rechecks the overlay before and after the body; it still prepares the WGPU Cargo selection, renderer, boot components, fonts and WGPU activation. A React server or React artifacts do not prove these WGPU products. If the cut is missing, invalid, lacks required WGPU prerequisites, or cannot be held, replay must fail; use the fresh route for a separately identified cut. The invocation is an owned dev command, not the earlier `repo serve start` target.

Before the child starts, the owner emits `WGPU prepared source: <JSON>`. Validate the JSON against `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧬️schema/wgpu-ready.json`: version 1, exact 64-hex sourceDigest, sourceRoot, renderer directory, and exact renderer output roster and SHA-256 values (JS, Wasm, and any admitted snippets). For replay require sourceDigest equal to the requested React cut. The record establishes prepared products, not a listening server: wait separately for the same owned child to emit `WGPU browser ready: <actual-url>?plugin=shooting`; check its live owned process and actual listener before probing. The source cut must remain held during all checks.

The serving code `📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts` requires the issued cut, control, and exact overlay execution root. Its Vite configuration `🌐️server/🎚️config/🟦️.ts` selects digest-scoped renderer and fonts from the original workspace products, the held overlay for server source and generated boot, and the digest-scoped activation/module roots. The mount `/renderer-modules/wgpu` serves the captured renderer root; independently compare the HTTP JS and Wasm response hashes and any used snippets against the ready record, and correlate the actual process, overlay, cut holder, source receipt and activation receipt. Use the actual observed Vite URLs and successful responses, never a guessed cache or newest lane.

The ticket `cut-preflight.mjs --cut <record.sourceRoot> --holder-pid <actual-holder-pid>` can verify the explicit cut and holder, subject to its listed React-oriented required inputs. Its optional `--overlay --entry-url --origin` branch hard-codes the React Shooting entry and is not a WGPU serving proof. For WGPU inspect the actual server/boot request URLs and mounted renderer hashes instead. Then run the existing `browser-wgpu-probe.mjs` with `SEMIO_WGPU_PROBE_URL` set to the observed WGPU service origin; the probe does not itself establish source provenance. A pass requires the separate provenance checks as well as browser results. No service or probe was launched for this update.


## Explicit WGPU Provenance Check

The ticket-local `wgpu-provenance.mjs` accepts only explicit coordinates:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/wgpu-provenance.mjs' --record <ready-record-json-or-log> --cut <record-source-root> --overlay <owned-wgpu-overlay> --holder-pid <actual-cut-holder-pid> --origin <actual-wgpu-origin>
```

It validates the ready-record schema and digest against the held cut, verifies the live holder and identical overlay receipts, hashes the WGPU server/config/HTML and generated boot against the cut and overlay, and compares every ready-roster renderer file to its local bytes and HTTP response. It also checks the served HTML names the WGPU boot route and that its response matches the overlay boot. A matching holder PID is evidence of a live cut holder, not independent proof that the supplied process owns the listener: correlate the owned process and actual listener separately. The verifier was parsed and its missing-input and mismatched-cut negative paths returned match:false; no live positive run has yet occurred.


## React Digest Replay

Snapshot `26fc96031d478f17d139138fe1d892479cee9c0a4335bb78e28aa5642ddcf083` verified with no changed or extra entries. The retained replay built editor Wasm in 3m 50s and published the cut-qualified package `901f7777ac37d0b41cc143fe`. The next graph Wasm build failed with Rust E0433: `semio_framework_value_native_decoding_loan` unresolved at `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/🦀️.rs:48`; failing package `semio-os-store-text-io`. No browser was served.

Current live source has since changed the argument type to `semio_framework_value::native_decoding::NativeRetirementDecodeControl`, and its manifest has one direct native-decoding-loan dependency absent from the held cut. Bun TOML and Python tomllib independently resolve that dependency to the canonical loan package. The fresh cut must include these already-live changes. Surface/editor products are qualified by the old digest; lower Cargo unit-cache reuse is possible but a new cut cannot be asserted to reuse complete products.


## Current React Acceptance

The held full-workspace Cargo preparation now includes physical member manifests in its receipt and refreshes the actual selected workspace before cut capture. A two-member neutral fixture and Python TOML oracle passed 1 test / 5 assertions. This allowed the normal run to refresh the root and framework locks, then pass the previously failing locked fetch.

The 0c8c held cut built surface Wasm (6 browser-owner tests, 782 assertions) and editor Wasm. Graph compilation then found a missing checkpoint argument in the boxed snapshot receiver. The live owner now passes the existing caller-supplied checkpoint into `admit`; its boxed test gained a neutral callback-identity assertion. Its targeted native Cargo check was canceled while waiting for capacity, so the Rust test has not yet run.

The following 984e cut includes that exact fix and passed cut/holder preflight. Its surface build failed when the DSL rustc wrapper exited status 1 without a captured compiler diagnostic or signal under heavy memory contention. The compiler image had 4.48 GiB free when admitted; disk or memory pressure was not proven to cause the exit. The cut exists but has no live holder; 715 current Shooting/entry and receiving source/manifest paths match it byte-for-byte. No application server or browser probe has run.

## Compiler Wrapper Mode Collision

The fleet and local compiler wrapper entry sets can have the same sealed closure digest while selecting different entry files. Before the fix, both POSIX shims used the same digest and runtime filename, so either mode could overwrite the other. The local entry refuses execution unless SEMIO_UNIT_CACHE_REMOTE=off; this is consistent with the previously observed silent fleet-mode failures. The shim identity now incorporates the selected entry relative to the seal, retaining the existing filename width, and the compiler store selects its wrapper from the issued child environment. The fail-closed local guard is unchanged.

The language-neutral mode fixture is checked by Python JSON independently and by Bun against real sealed local and fleet wrappers. The regression failed before the change on the shared shim path, then passed with the existing stand-in test (2 tests, 18 assertions). The adjacent launcher test passed (1 test, 15 assertions). The held 984e replay uses local-only settings and progressed past the earlier surface failures; its captured Cargo jobserver reports -j1.

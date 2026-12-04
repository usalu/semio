# Process3D Development Boot Closure Audit

Checked 2026-12-04 01:27 CET.

The repository's runtime component closure implementation selected Process, Concrete, Metal, Robotic and Wood from the generated Process3D catalogue. A read-only independent traversal of their nearest Cargo lockfiles reached 1,178 packages for the Process component and 676 for each extension, resolving every dependency reference. The Draw drawing crate occurs elsewhere in the large Hub lockfile. No resolved dependency path from these five component roots reaches that crate. The variant declares no additional source engines.

The live root dev runner calls the same workspace-wide missing-mount scan during capability declaration and again before boot builds. Draw is one of its resulting requests even though the five component dependency closures exclude the Draw crate. This does not establish that every source mount and every renderer support action is independent of Draw. That stronger proof needs the same source-scan rules used by the build and the exact selected support and engine producers.

The repository graph inference already has a separate declared `@semio-tech/framework-os-dev:dev-process3d-react-prototype` path. Its activation target depends on the prepared graph and the latter selects the session, support, fonts, renderer engines and boot component producers. Each component's prerequisites are resolved independently. The root dev command and the graph path should share this plan so capability declaration and actual execution see the same inputs. A current-policy inspection returned a typed refusal because the local machine had no sealed project graph for that project. The direct full planner attempt through the light tool route hit Warden's memory limit. The bounded catalogue and lockfile verification then succeeded without invoking a compiler or graph rebuild.

The existing dev launcher was left running and still awaits the Draw prerequisite. The React serve owner uses `S_OS_PORT` if explicitly provided. Otherwise it allocates an instance port later and publishes that value after a TCP readiness check. The catalogue's 6022 entry does not determine the live port of this launch.

## Draw producer and frozen build evidence

The active Draw prerequisite owns the drawing crate’s mounted `🤖️generated/📇️registry/🦀️.rs`. The draw project declares `graph-generate` outputs under that generated directory. The mount is absent from both live source and the actual held V4 WASI source. Both Process and Robotic compiled on V4, and neither of their Cargo dep-info files mentions Draw drawing. This directly rules out that missing mount as a build prerequisite of the two frozen WASI components.

During birth the root launcher adds every workspace scan result to the capability set. During execution the live and prepared routes scan the workspace again. The scanner associates a path with a producer by declared output coverage or a nearby generator, without retaining any relation between the source containing the mount and the selected launch plan. The graph plan already selects the component, renderer, fonts and other support owners. The shared dev prerequisite plan needs to retain each mount’s observing source and select the producers reached by those actual owners. The Process3D contribution declares the Vite config and browser entry without a browser session factory. The untested renderer and support producers still need their own proof before the launcher selection changes.

The live engine selector resolves the Process3D contribution to the renderer facet, selecting Surface, Editor and NodeGraph. A separate lock traversal resolved every dependency reference for those three exact owners and the named font compiler. Their reachable package counts and Draw drawing hits were `semio-framework-surface` 473 packages, 0 hits, `semio-framework-editor` 444 packages, 0 hits, `semio-os-node-graph` 1105 packages, 1 hits, `semio-framework-canvas-font-assets` 2 packages, 0 hits. Browser support publishes Preview2 and the shard worker through the TypeScript support script. The descriptor emitter, exact generated-source ownership within selected packages, and activation graph still need validation before changing the launcher.

The NodeGraph package does reach a Draw model through the locked dependency path semio-os-node-graph → semio-os-kernel → semio-os-store-member-open-store → semio-s-artifact-draw-drawing-model. Its model library source lives at `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs` and has no direct generated mount. The exact package `semio-s-artifact-draw-drawing` that owns the absent registry did not appear in the renderer lock traversal. The selector must distinguish the two crates; any package-family filter would misclassify this path.

The managed descriptor emitter contract builds the `semio-plugin-describe` package with its exact descriptor binary. A lock traversal rooted there resolved 844 packages and found 1 Draw drawing dependencies. The absence of the Draw registry in the main Process and Robotic compilation evidence therefore extends to the emitter dependency graph. This still leaves activation graph and generated-path resolution to verify.
The emitter reaches the same distinct Draw model as NodeGraph through `semio-os-kernel` and `semio-os-store-member-open-store`. The specific package owning the absent registry is outside this closure.


## React activation inputs

The live React route invokes activation after browser support, selected components and renderer engines are available. The activation owner reads the selected session and projected catalogue, inventories Preview2 and shard-worker files, reads the existing font publication, classifies the staged component receipts, collects artifact digests, stages extension assets and publishes the activation receipt. Extension activation rewrites imports and publishes those files through the artifact store. These activation steps have no Cargo or generated-Rust child. The explicit stale-host retry goes back through the same selected host model preparation inspected above. Therefore this branch of the true Process3D React launch does not introduce a Draw registry prerequisite. The remaining selection work is to derive generated Rust mount ownership within the full producer closure and to enforce that same scope at both declaration and execution.


## Production graph generator selection

The repository graph’s actual `nativeDependencyRoots` and `nativePreparation` functions ran against the current taxonomy for all ten Rust producers of the Process3D React launch. None reached `semio-s-artifact-draw-drawing` or selected its generator. Process walked 837 local crate roots. Concrete, Metal, Robotic and Wood each walked 623. Editor walked 148, fonts 1, Surface 192, NodeGraph 459 and the descriptor emitter 370. The union retained five declared targets

- `@semio-tech/assets:build`
- `@semio-tech/dsl-derive-rs:generate-schema-index`
- `@semio-tech/framework-schema:generate`
- `@semio-tech/ui-rs:generate`
- `@semio-tech/ui-styling-tokens:generate`

The separate lockfile walk agrees on exclusion of the Draw registry owner. This establishes that the existing scoped planner can select generator contracts for the real Process3D React route. The three root dev call sites still use the workspace-wide scanner, and this result does not cover the separate native and WGPU routes. The reproducible inspection lives in `audit-process-dev-native-generators.ts`.


## Shared manifest closure parity

The existing Cargo manifest API in package scope, with tests excluded, agreed exactly with the graph’s local crate set and generator target set for each of the ten measured producers. Both resolved the host-side native transpiler as a one-crate eleventh producer with no generator. Every shared closure returned an empty unsupported-input list. This means the launcher can use the existing shared Cargo closure API without importing graph inference internals or adding a second traversal implementation. The five generator targets remain the union.

Capability declaration occurs before the runtime catalog freshness and publication check. A cold launch therefore cannot derive authorized child commands from an installed catalog alone. The shared input plan must resolve the selected producer roots from source declarations before issuing capabilities, then match the refreshed runtime/catalog selection before launching the children. The root route and prepared-cut route also select different component scopes, so a change limited to just their execution scan would leave capability declaration overbroad and risk a scope mismatch.


## Cold source catalog selection

With the generated catalog environment unset, the normal authored publication provider, registry package filter, descriptor admission, playground parser and runtime component closure selected Process, Concrete, Metal, Robotic and Wood. The scoped publication contained 74 admitted rows and withheld Remodel with an invalid descriptor. Process3D has no variant-declared extra engines and its development contribution points to the Process variant schema. The result matched the five component identities from the generated catalog. The cold path reads committed, identity-checked component descriptors because contribution topics needed for the closure are declared there. Source manifest names alone are insufficient. The audit uses the default specific application publication; a production planner must use the same provider-selection mechanism as the launcher, including explicitly selected publications. See `audit-process-dev-cold-catalog.ts`.


## Scoped live React generation

The Original request and live React execution now use the same scoped prerequisite planner. The planner selects the authored catalog provider, reads the committed descriptors, computes the boot component, renderer engine, declared engine and support package closure, and limits missing Rust generator requests to the declared contracts consumed by that closure. The prepared source-cut, WGPU and native launch routes retain their separate preparation policies.

The focused Original check and the independent SQLite fixture passed. The same run exercised the pre-change workspace-wide selection and returned eight unrelated targets, including Draw. The scoped Original returned zero generator children because the five relevant targets already have their required mounts. The full focused Bun test initially exceeded host memory before reaching the assertion. The equivalent live-source check ran successfully through the bounded standalone harness.

At 04:14 CET the old Draw-waiting invocation was terminated and collected. Its replacement was started through the normal `repo ./📜️script.ts dev playground process3d react prototype` command, which initially queued for the host admission grant. A listening port and runtime verification are pending.

The replacement passed Original admission, refreshed the real catalog, completed the scoped generated-input step without launching Draw, and published the browser support shims and shard worker. The running process tree still had no TCP listener at this checkpoint.


## Descriptor emitter preparation and catalogue repair

The first scoped launch got past Draw and then exited after Cargo dependency synchronization failed repeatedly with status 101. The root workspace test-file planner depended on a deleted build-operation catalogue crate. The catalogued JSON and its Rust source module were already at the authored operations directory. The test-file planner now mounts that Rust module directly and removes the invalid Cargo dependency. No second catalogue or compatibility crate was added. An independent Python TOML/JSON check confirmed the removed dependency, the existence of the remaining explicit Cargo manifests, the Rust mount’s existing target and its exact authored JSON bytes (SHA-256 `0e26ba8dada3a51e73e4b5559e6f8ce850098d176944e0a4ff1fecea9dd9dbca`).

A fresh canonical dev launch started after the first invocation was terminal. It passed root startup again. The patched native dependency preparation and HTTP readiness have yet to report a final result.

The repaired invocation completed Cargo dependency synchronization. The managed `cargo update` added the test-file planner to the root lockfile with its seven actual dependencies and no removed catalogue crate. Source admission then completed for the scheduler prerequisite within descriptor-emitter preparation. The emitter has no published completion and the dev process has no listening port.


## Emitter receipt and scoped-source verification

An independent streamed rehash verified the installed emitter compiler receipt against its index, then matched 2,081 unique workspace source paths against the current tree. 1,733 matched, 346 were changed and two were absent. This count excludes workspace Cargo invocation inputs and immutable cache inputs. All 348 source differences were under the framework, so the emitter rebuild reflects substantial real source drift. The live emitter progressed from the proc-macro2 build-script admission wait to the unicode-ident admission wait.

The five authored Process test files passed again on current source, 15 tests and 48 assertions. The extra cross-variant check for Raster React through the new birth planner was canceled by the host Warden before it emitted a result. The actual Process3D invocation and the standalone Process Original check already passed the scoped prerequisite step.


## Share registry admission during cold planning

Cold React planning and catalog publication now project playgrounds from the same admitted component entries they already have. This removes a second descriptor admission pass. The projector also skips example descriptor and asset reads for owners with no playground rows. An unregistered variant can still form its Original request, but cannot authorize any generator, and the serve route continues to check variant membership in the refreshed catalog.

The cold source audit passed with 74 admitted owners and matched the live published Process3D row’s host, engine list and development contribution. An independent Python check confirmed the exact five expected boot owners. The managed Raster and unregistered Play Raster Original cases remain queued. This refactor has not restarted the already live Process dev build.


## Mesh trait ownership · 2026-12-04 05:48 CET

The scoped dev launch from session 86599 exited 1 after the native plugin descriptor emitter reached the Mesh engine. The compiler reported four E0117 errors: a PolygonMeshSource retirement implementation and three DslField implementations for the model’s channel types remained in the engine after the types moved. The implementations now live in `semio-framework-mesh-model`, which owns those types. The channel code uses the existing Value re-export of the same decode control type. No Cargo dependencies changed. An independent check confirmed that all 12 channel variants, names, and ordinals still agree with their enum declarations and borrowed DSL shapes.

The canonical Process3D React development command was restarted as session 2430 after the previous invocation was terminal. It is waiting for its initial memory reservation. The Rust rebuild and HTTP listener are pending.

At 2026-12-04 05:55 CET, session 2430 emitted actual Cargo artifact events with `fresh:false` for `semio_framework_mesh_model`, `semio_framework_mesh_engine`, and the `semio_plugin_describe` library. The former orphan errors are cleared in the production build. The separate `semio-plugin-describe` executable, final sealing, generated descriptor refresh, and HTTP readiness remain pending.

At 2026-12-04 06:45 CET, session 2430 remained alive after a 2,729-second memory wait ended the first descriptor attempt. Its source custody also detected changes to inputs in the DSL, Mesh, and selected Cargo.lock. The existing build path took an automatic retry in the same launcher. The second broker reports a 4,915 MB budget and the 4,096 MB final unit waiting for physical admission. No listener or descriptor-executable receipt has been observed.

The sibling React planning gate completed 2026-12-04 06:49 CET. The same production Original planner accepted both declared invocation fixtures with their expected build mode and no unrelated generator children. The unregistered `play-raster` recipe received no generator authority. An independent Python check matched both results to the authored fixture. The correctly classified planning job succeeded under its 1,280 MB limit after the 768 MB limit stopped the first attempt at 771 MB.


## Playground session staging · 07:43 CET

After the concurrent root manifest edit triggered the normal source retry, the live invocation staged a Process3D session with five catalog plugins and entered generated-input preparation. In the launcher, this session publication precedes browser support, component verification, engine preparation, activation and the serve call. The launcher and its descendants still had no TCP listener at the latest check.


## Descriptor selection retry · 07:48 CET

The canonical launch exited 1 during emitter selection, after successfully building the native descriptor executable. The last source recheck returned a plain error when it found changed inputs, so the existing source-retry path did not classify it as a concurrent edit. The failing log did not name the changed path.

The selection now reports the first changed source or Cargo input with the repository’s typed concurrent-edit error and its path. This hands the refusal to the enclosing bounded recapture logic. A missing compiler index still fails immediately, and the same exact binary, receipt and index checks gate retention. The fixture reproduced the missing retry classification before the fix. All 16 prerequisite tests passed afterward with 101 assertions, including the SQLite comparison of the source-selection outcomes. The fixture bindings also gained the current caller-checkout check needed to execute the production function.

A fresh canonical launch started after the first invocation was terminal. It remains live under its own session. The dev server has not yet supplied a listening port.


## Published emitter input comparison · 07:51 CET

The production freshness functions compared the retained descriptor emitter receipt `15da0e522080123d2ac9065e1a18c439e926e8448c700831e3469451ef442d2c` with the live workspace. They found one source difference among 2,106 checked rows and no Cargo input changes. The differing source was the generated DSL schema-document index. An independent comparison verified the retained input digest and found that the current index removes 102 schema entries across four machine-local `units/sealed/` roots. No authored root changed in that comparison.

The current schema-index generator already excludes the anchored machine-local directory. Its six stability tests passed with 7,659 assertions, including the independent glob check. This audit explains why that published emitter needs a current source check and rebuild. The previous terminal error carried no path, so this sample cannot assign its exact historical cause. The new dev launcher continues through admission and source preparation.

## Schema index consumption · 08:47 CET

The `mutation_leaf_referenced_documents` derive consumes the document index to resolve transitive schema references for the payload’s selected root. The current reader observes the whole file and parses and validates all roots before choosing one. The removed machine-local entries were outside the authored roots, but the prior comparison did not prove emitted binary equivalence. The current descriptor emitter should keep its freshness dependency. A narrower future build can issue a root-sharded index with an independently validated inventory and declare exactly the shards consumed by each compiler unit. Generator and consumer need to change together.

The canonical dev launcher remains in its managed emitter build. The latest calm admission observation had 4,299 MB available against the 4,096 MB unit estimate and 2,458 MB guard margin.

## Current launcher returned to Cargo planning · 08:50 CET

The active dev launcher passed back into `playground:components` Cargo planning after the descriptor-unit admission wait. A captured `cargo:planning-capture` failed with Cargo exit 101 because the manifests changed after its pinned lock was settled. The same still-live launcher returned to foreign-source and path-envelope capture. The retry has no terminal descriptor result and no listening TCP socket. No other launcher or independent lock mutation was started.

## Locked retry entered Rust compilation · 08:51 CET

After the last captured lock rejection, the existing dev launcher entered a new managed Cargo build for the descriptor emitter. The structured compiler stream recorded 477 fresh units and eight newly built units at the checkpoint. A live Rust child was compiling OS Store Engine Branch. No assembled emitter target had appeared in the new stream. The dev process tree still had no TCP listener.

At 08:56 CET, the locked dev retry reported 563 fresh artifact units and 29 newly built units. The new `semio_plugin_describe` artifact was the library (.rlib and .rmeta). The launcher was reading build provenance. The binary and TCP listener were not observed in the sampled output.

## Source budget refusal and new dev attempt · 09:17 CET

The previous canonical dev owner ended with exit 1 during source admission for `semio-framework-pack-json`. Its observed closure totaled 263,920 bytes against 262,144. A concurrent change removed a bounded-buffer module declaration. The current static estimate for the root-selected production modules is 260,380 bytes. That estimate needs the actual admission verdict. The canonical dev invocation started again in session 93414 after the terminal failure, with the same admission policy. No port has been verified for it.


## Current launcher exercises the resident-server branch

The earlier canonical dev owner had compiled some dependencies, then spent several minutes with no compiler unit admitted. It was retired gracefully after the focused capacity-forwarding suite passed eight tests and 34 assertions. The replacement canonical dev process entered the resident-server branch, which deliberately starts its handshake while requesting a root grant in the background. The actual launch therefore exposed a separate coverage gap. The tested foreground handoff does not establish how the resident descriptor prerequisite acquires its required allowance. The current launcher is live, and no serving port has been observed.

The current dev owner progressed from registry synchronization to detecting a stale descriptor emitter and starting that rebuild. The resident grant repair now has 19 passing root and resident cases and three passing Cargo adapter cases, plus a direct boundary test that captures a real isolated ledger grant before artifact production continues. Its downstream producer is mocked. The currently running dev process predates the resident repair, and remains live without a listener. The current native and browser handles were also live through the next 45-second observation.

The second launcher reached the descriptor compiler, where the live Cargo process lacked the grant envelope and serde_core waited with no unit admitted. That launcher and its tracked children exited on a graceful owned stop. A fresh canonical Process dev launch now exercises the tested resident handoff directly. Its log is process-dev-side-2026-12-04-resident-grant.log and its original handle remains live. The focused resident and Cargo adapter checks do not substitute for a serving endpoint.

## React listening address

The active React dev selects its address at the ServeScript stage, after boot component preparation and activation. It has no listening socket while the emitter prerequisite rebuilds. The serve path accepts a valid explicit S_OS_PORT and otherwise allocates a port. It binds 127.0.0.1 by default and 0.0.0.0 in a devcontainer. The emitter rebuild is conditional on the required boot publications and is avoided when they are already current or the request supplies a valid published emitter. The current dev launcher is using its original invocation and continuing to compile.

## Retained 1,536 MB dev retry

The previous canonical root reached the semio_framework_manifest_arg_schema unit, which predicted a 970 MB need against its 768 MB grant. It repeatedly failed authenticated parent growth. This size cannot fall back to serial compilation after growth fails. The Cargo child was alive with only its admission wrapper and no active compiler or listener. The owned launcher received SIGTERM and its terminal status was 143. All four recorded descendants and owners were verified gone before starting a fresh canonical invocation through repo capacity run with 1,536 MB. The choice covers the observed estimate and inherits a retained grant under the current implementation. The replacement still owes a serving endpoint.

# Requester Activation Path, 2026-12-02

## Result

The completed `repo cargo` artifact alone is not an installed browser module. The canonical `component` CLI accepts a manifest and optional published-emitter pin, then calls `buildComponentClosureV1`; it has no input for an existing Wasm or Cargo report. It launches its own managed Cargo passes and may reuse matching caches; it does not guarantee a cache hit or avoid another compilation. The managed Cargo log is not the JSON format expected by `stage-live-requester.ts`: its first JSON row must identify `lane`, `cargo`, `rustc`, and, for sealed sources, `sourceSeal`, followed by Cargo artifact and build-finished rows. Do not manufacture such a header or claim its source witness inventory is complete.

## Canonical route

From the repository root, after selecting a verified published emitter pin if required:

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END'
D='🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript'
P='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts'
M='🌎️hub/🧩️compositions/🌀️procedural/🧩️component/📦️packages/🦀️rust/Cargo.toml'
SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en repo capacity run --memory=2048 --cpu=1 -- repo tools exec --light bun -- "$T/native-launch.ts" . repo "$P" component --manifest "$M"
SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en repo tools exec --light bun -- "$T/native-launch.ts" "$D" repo ./📜️script.ts activate generation3d react prototype
```

The component driver reached 1,654 MB without an enclosing grant in a later lightweight launch and the host warden killed it during heavy swap. The example uses a retained 2,048 MB reservation to cover the outer launcher. Nested Cargo can inherit that reservation when it satisfies its current admission minimum. The compiler can require more memory for later steps. The component CLI performs build, describe, materialization and publication; check its successful outcome and receipt before activation. Emitter pin syntax must be taken from `componentInvocationArgumentsV1` and `descriptorEmitterPinArgumentsV1`, with digests verified against the actual emitter. Activation checks each session plugin's descriptor identity, bridge, marker and re-hashed source receipt, refuses a stale primary, excludes other unhealthy components, digests selected files and support, installs selected extensions, and writes the activation receipt. It may succeed while a non-primary component is excluded: inspect warnings and the receipt for procedural, BRep and Math. This is not a full-graph build, but can run substantial Cargo planning and work.

`serve-generation3d-native.ts` first checks a runtime override at `components/🌀️procedural` for a `development-component:procedural` marker. If one exists, it shadows the freshly published module route. To install the new receipted component after canonical publication:

```sh
repo tools exec --light bun -- "$T/install-local-procedural.ts" react "$PWD/.cache/b/p/m/browser/prototype/modules/🌀️procedural" "$PWD/.cache/b/p/m/browser/prototype/runtime/react/generation3d"
```

The installer requires descriptor, bridge, JS, core Wasm and receipt/source files, stages under its artifact lease and compares the aggregate before/after digest. The activation receipt alone does not refresh this optional requester override. This command changes the runtime; it does not independently prove receipt freshness.

## Isolated candidate from existing Wasm

`repo tools exec --light bun -- "$T/preview-procedural-component.ts" <absolute-wasm> <unique-label>` transpiles the exact supplied Wasm, probes its compiled guest descriptor and writes `🗑️generated/bridge-current/<unique-label>/modules/🌀️procedural`; it does not compile or create a component receipt or installer publication marker. This is diagnostic, not canonical publication. The evidence-only installer accepts only a candidate carrying `🧾️native-compiler-evidence.json` with matching descriptor and all core byte counts and hashes; it requires an explicitly isolated runtime and prints the verified staged digest. `stage-live-requester.ts` can produce that evidence and optionally a complete receipt for a matching direct-builder JSON log and valid source witnesses, but no current adapter accepts a managed `repo cargo` log as this evidence. Do not copy old evidence onto new bytes. The existing installation form is `install-local-procedural.ts react <candidate> <isolated-runtime> --native-evidence`, subject to those preconditions.

## Freshness and selection

Use the successful Cargo compiler-artifact entry and build-finished row to select the emitted `semio_hub_procedural_component.wasm`, and SHA-256 its bytes; avoid mtime-based selection from a shared lane. Record the matching snapshot and source witness status. For a receipted publication, inspect `🧾️receipt.json`, `🧾️sources.json`, `.semio-artifact.json`, all manifest files and their nonzero sizes. Compare the receipt's whole-component hash and size to the selected raw Wasm; compare descriptor digest and the source list through `stagedComponentFacts`/`readComponentSourceVerdictV1`, which re-hashes the recorded source set against the current tree. Compare the staged aggregate with installer output and the activation receipt, then fetch the ordinary module URL and compare its core Wasm SHA-256 to the installed core. A transpiled core hash differs from the original component Wasm hash. Freshness warnings or a receipt with missing witnesses cannot establish current-source equivalence.

`verify-staged` from the prior audit checks descriptor, shipped and staged component identities and activation presence without a full graph, but compares shipped profile against prototype staged output and may fail even when a prototype is usable. It does not hash every staged file. BRep and Math should be selected from the current activation/session receipt and checked for source verdict, full module roster, core and descriptor digests; `installed-procedural-vite.ts` permits native-evidence candidates for explicit BRep/Math overrides and caches their selected file roster, so verify served URLs and restart or reselect when changing those overrides. A candidate module's existence alone is not a freshness proof.

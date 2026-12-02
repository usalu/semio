# Graph-Free React Activation Audit (2026-12-01)

The canonical activation owner is 🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts; its router is 🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts. After managed component publication, the graph-free invocation through the existing ticket provider envelope is:

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END'
D='🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript'
SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_PLUGIN_CATALOG="$PWD/.cache/b/p/m/browser/prototype/sessions/generation3d" SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en repo tools exec --light bun -- "$T/native-launch.ts" "$D" repo ./📜️script.ts activate generation3d react prototype
```

This is derived from current source, not run in this audit. The envelope issues repository providers and native-owner capabilities; the invoked script is the real activation owner. Activation requires the already published exact generation3d playground session, component modules, preview2 and shard support, and font artifact. It checks prepared components, requires the primary procedural plugin to be healthy, digests selected artifacts and support, publishes extensions, and then publishes the activation receipt. Missing or excluded components can still prevent a usable boot. It may acquire artifact/lease controls and write runtime activation, extension and freshness publications. It does not compile components. The old ticket wgpu-native-activate.ts manually constructs a receipt without those checks or extension publication; it is not the canonical owner.

Inspect .cache/b/p/m/browser/prototype/modules/🌀️procedural/🧾️receipt.json, 🧾️sources.json, .semio-artifact.json and the files named by the manifest. At audit time the module exists, the manifest names three core wasm files and the staged receipt names prototype wasm SHA-256 4b27bf5bf5ab866ffde35f6f616ab51538d38c04629a117da21a393314407c77. This is a snapshot of an existing publication, not evidence that the currently running Cargo output has been published. Re-read it after the driver settles and compare against that driver’s receipt and wasm bytes.

The current canonical graph-free convergence checker is:

```sh
SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en repo tools exec --light bun -- "$T/native-launch.ts" "$D" repo ./📜️script.ts verify-staged --variant generation3d --catalog '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'
```

This command is also source-derived and was not executed. 🔎️verification/🧾️convergence/🟦️.ts checks the committed semantic descriptor against the shipped component receipt, hashes the shipped wasm, compares its hash to the staged receipt, verifies manifest files and a core wasm exist, and checks plugin presence in the React activation receipt. It reports every registry component and exits nonzero on any divergence or withheld catalog diagnostic. Limitation: the checker explicitly selects SHIPPED_COMPONENT_PROFILE for the dist deliverable but prototype for staged modules and activation, so a prototype-only publication need not converge with the shipped deliverable. A passing row is meaningful, but failure is not proof the prototype package is invalid. The checker does not independently hash every staged file or prove the current running build produced the package.

## Current catalog for activation

The repository catalog reader resolved the already published Generation3d session projection to the required procedural editor. The published session and configured generated catalog differ globally, but their Generation3d row and all 13 selected plugin rows compared identically. Pass that session path as `SEMIO_PLUGIN_CATALOG` when invoking the activation owner, so required-host resolution is anchored to `procedural`. Preview2, the shard and the font have their expected staging markers. Full content and source freshness still depend on the canonical activation checks.

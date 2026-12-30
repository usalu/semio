# fcd carried-build recovery audit

No currently established remote path can produce a trusted fcd browser module and descriptor. The fleet does expose a supported raw WebAssembly return route; it needs a generated-output projection of the held fcd cut and a separate authenticated component-build receipt/packaging integration before its output can be admitted as the Flow browser product.

## Source and execution

The catalogue registers `cargo carried` for `repo fleet run`. It accepts a source folder or carried-manifest digest, Cargo action, target, packages, configuration, output and one workspace path. The sender walks all non-excluded source entries and rejects non-files including symlinks (repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/📤️send/🟦️.ts:42–47). Its schema policy (same subtree /🧳️carried-source/🧬️schema/🔣️.json) excludes node_modules, .cache, target, .git, .DS_Store and ticket output; there is no include or closure selector.

The held fcd receipt reports 197,967 files, 321 links and 2,005,015,557 bytes, under the carried source count and 8 GiB content limits. Of the 321 listed links, 319 fall under excluded node_modules. Two do not and would cause direct carry to refuse:

- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/📦️packages/🟦️typescript/dist`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/📦️packages/🟦️typescript/📤️dist/prototype`

Both point into the same local build-output cache. Checkout snapshot's authored schema explicitly declares `dist` and `📤️dist` generated output link directories. The existing `withProjectedCheckoutSnapshotV1` (framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts:999–1035) holds and verifies the original cut and row ledger, computes the exact generated-output-omitted digest, captures from that held root, verifies the projection, and borrows it only for a callback. Its non-test integration with carried upload was not found. A clean smallest source-side integration is to borrow that projection inside the entire carried upload/execution/receipt operation, preserving its relation to the fcd parent; do not make a blanket symlink exclusion or modify the held fcd cut. Fresh playground source capture omits generated outputs but is a new cut and is not evidence that it is fcd.

Once that integration supplies a projected folder, the syntactic raw build candidate is:

`repo fleet run --on any cargo carried --source=<held-projected-root> --action=build --configuration=prototype --target=wasm32-wasip2 --packages=semio-hub-flow-component --output=<ticket>/🗑️generated/remote-flow -- 🌎️hub`

The component manifest in fcd is `🌎️hub/🧩️compositions/🌊️flow/🧩️component/📦️packages/🦀️rust/Cargo.toml`, whose workspace is `🌎️hub`. The command is conditional and was not executed: package/profile parity with the component driver's exact prototype-00-lean pass, source projection, fleet admission and output integration still require proof.

## Artifact custody and worker status

The remote artifact collector returns only Cargo-reported requested-package `.wasm` files, each content-hash checked, at most 64 files / 1 GiB total (remote-operation/📦️artifacts/🟦️.ts:25–39). It does not return the component driver's Cargo provenance observation, source-row model receipt, retained source/model authority, descriptor, or browser byte roster. `components describe` and retained browser materialization bind the model, Cargo provenance, compiler/toolchain, source cut and artifact owner before descriptor/bundle publication. Copying a raw remotely returned wasm to a module location would bypass that contract. A supported end-to-end remote route must return and re-admit the required authenticated build observation and exact source relation through those existing owner leases.

At sampling, g1-m14 reported ready but degraded while native promotion failed on semio-framework-repo-cache-custody. Fleet status also reported it drained until 2026-12-29T02:36Z for unsaved folders below .cache; RE status showed draining and no headroom. It later reported a sealed ready implementation but no proof that the scheduler drain cleared. g1-m12's live host was called free, but mesh status showed sync deliberately disabled and its readiness was stale; its source cannot be assumed current. g1-server advertised RE cargo capability and headroom but the host was busy at high CPU/load, and fleet why-not-ready did not recognize it as a fleet-store worker. Scheduler advertised only the server with non-draining headroom in the last query, seven queued and none executing; availability and exact carried-operation admission remain unproved. No build, cleanup, worker reconfiguration or source mutation was performed.

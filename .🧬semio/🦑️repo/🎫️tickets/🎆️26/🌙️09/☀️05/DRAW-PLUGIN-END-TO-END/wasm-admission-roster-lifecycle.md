# Wasm Admission Roster Lifecycle

Wasm Cargo admission previously returned the complete compilation graph and an iterable closing over it. The renderer kept the roster while wasm-pack ran for source drift monitoring and retained source proof, so that graph remained reachable throughout the child process. No process memory measurement was made.

The Cargo source admission owner now issues a thin selection from an already issued selection under its original control. It eagerly copies each path and digest in original order, including duplicates and conflicts, preserves the admission start time and selected workspace, checks the issued control during projection, and binds the new selection to the same authority record. Wasm admission calls this after actual graph admission and before retaining source bodies. The physical retained witness, conflict checks, drift limits, and proof are unchanged.

The prepared playground controller dynamically imports the renderer from its own module tree; that renderer statically imports the wasm-build facade and admission owner from the same tree. The held cut supplies selected Cargo manifests and source bodies. Existing process module caching can retain old code; a newly loaded launcher implementation may use the new projection with the same held cut.

Validation via repo Bun: thin projection and forwarding 3 passed / 20 assertions, selected-lock custody 2 passed / 6 assertions, wasm source-boundary and manifest 4 passed / 10 assertions, wasm admission 5 passed / 29 assertions. The wasm admission fixture had an obsolete import and binding for a removed retry function, neither used by the current production block; removing those restores its existing current-owner tests. No compiler or app was launched.

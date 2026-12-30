# Fleet artifact transfer investigation

The checkout-test remote action is a test verdict route, not a product artifact transfer: `checkout-test/📐️policy/🟦️.ts:198–206` rejects declared output paths; `checkout-test/🔌️client/🟦️.ts:101,118` ships no output paths and reads the action stdout. A running remote test therefore cannot return native components or their JSON/Pack descriptors.

The fleet mesh `read` is bounded whole-file retrieval. `mesh/🧬️schema/🔣️.json:74–83` protects `.cache`, ignores any `target` path component, and limits each file to 1 MiB. `mesh/🧺️lost/🟨️.mjs:1–22` also refuses traversal and symlinks. `mesh/🟨️.mjs:1122–1150` shows `adopt` streams a sealed replica/bootstrap code snapshot to a peer and installs that replica, not product artifacts. Neither offers a general return path for the native Cargo products.

The generic remote run catalog has no artifact output declaration. Cargo's available output route returns Wasm, not the complete release product. No supported end-to-end remote build and transfer route for this product was established in this read-only investigation; a complete local product build or an explicit product artifact offload contract remains necessary. No build or policy change was initiated.

# glTF source admission and emitter freshness

Read-only source observations, 2026-12-29. No Cargo or build was launched. The only new helper is ticket-local. The failed descriptor run’s source cut is `57a34f7fb826`; `🗑️generated/release-browser-descriptors-dec29-current-spr-ids.log:7335–7337` reports 4,007 active lines against 4,000 for `semio-s-artifact-stdio-gltf-editor`, at unit 682/833.

`readRustSourceClosureV1` resolves cfg-selected source and `rustSourceCountsV1` counts authored files, raw bytes and selected active lines; embedded data is separately counted (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts:8–15,35–37`). Cargo source admission uses these functions and raises this exact breach (`📥️source/🎟️admission/🟦️.ts:77–82`). The editor library target is `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/📦️packages/🦀️rust/🦀️.rs`, with manifest boundary 32 files, 262,144 bytes and 4,000 active lines.

Run the ticket-only advisory helper before retry:

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/gltf-closure-preflight.ts
```

It uses the actual closure and count functions, but a sampled wasm32/WASI cfg and no live compiler custody. It is an early check, not full source admission or a guarantee against concurrent edits. At observation it returned 19 files, 260,047 bytes and 3,977 lines for live source, 2,097 bytes and 23 lines below the boundaries. Passing `/Users/ueli/.l/3f08/c/57a34f7fb826` as the optional first argument returned 19 files, 260,647 bytes and 4,007 lines, exit 1, reproducing the failure. Both sampled cfg and empty cfg yielded the same counts on that cut.

An older cut `be6ea7926ce6` completed 832/832 units in `🗑️generated/release-browser-descriptors-live-recursive.log`, including the units after its glTF editor; that is evidence for the older cut only. The current run stopped at 682/833. Its progress records aggregate bytes and file counts, not per-unit active line totals. The unvisited current units cannot be certified from that log; a complete definitive check requires their exact compiler graph, cfg and source admission.

The failed run did publish the native emitter first: log line 7115 records the prerequisite `complete/result:built`. The held publication at `.cache/b/p/m/browser/release/tools/descriptor-emitter/darwin` includes a successful `compilation/receipt.json` with 620 units and 3,172 hashed input rows; no glTF or `✏️s/` paths occur in its recorded inputs. A glTF-editor-only source edit does not by itself invalidate this emitter. However, the actual first-party `staleDescriptorEmitterInputsV1` read-only check on that receipt checked 2,236 workspace inputs: zero stale against cut `57a34f7fb826`, but nine stale against live workspace at the observation time. They are framework root, kernel return JSON, causal replication, UI builder, manifest actions and view-model, job failure, store replay probe and backbone replay files. These concurrent changes mean a fresh live-cut retry is expected to rebuild the emitter unless the normal fresh check sees them return to their recorded content. Cargo manifest/lock/config and publication custody checks also remain authoritative. Do not equate an isolated editor edit with the current live-workspace state.

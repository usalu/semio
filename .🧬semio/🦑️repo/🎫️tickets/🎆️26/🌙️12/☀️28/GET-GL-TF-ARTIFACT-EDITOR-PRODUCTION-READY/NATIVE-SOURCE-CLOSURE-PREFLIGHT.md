# Native source closure preflight

Using advisory source manifests from the last published ordinary stdio and stdio-mesh browser component receipts, 676 live Cargo manifests yielded 660 extant library entrypoints. The canonical `readRustSourceClosureV1` was run on those roots with basic wasm32-wasip2 target cfg and no feature cfg (run 20270101T162421163Z-88199-ygyg98). It passed 658 roots. The source reader reported an unresolved module in `🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/🎟️source/🦀️.rs:6–8`: declared `🪪️staged-origin.rs` was absent at the live check, and `OriginalJsonStagedSource` is reexported. One DSL derive expansion root failed because this lightweight runner did not supply the generated-source callback, so it remains unassessed.

The historical inventories do not establish the current frozen dependency graph. This check omitted Cargo feature cfg and generated callbacks; it cannot prove the full current component closure or compilation. The peer-owned mounted child receipt module appeared during the scan. No product file was edited and no Cargo build was started.

## Frozen-source invocation

Run from the workspace root with the exact absolute managed snapshot path:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/native-closure-check.ts' /absolute/path/to/snapshot
```

The script validates snapshot origin and short digest, reads the stored 660 historical library roots from `native-closure-roots.json` relative to the captured root, and also checks the explicit mounted-child and staged-origin module roots. Exit 1 indicates detected errors; exit 2 indicates no detected errors but at least one unassessed generated input. Neither outcome proves the current feature-specific compiler graph. On historical cut 63f90442cc6e (run 20270101T162644001Z-33145-0rb8sr), it reported missing mounted-child receipt, json-payload and linked-input modules, plus one unassessed generated derive root. Those are historical-cut observations, not current live-source claims.

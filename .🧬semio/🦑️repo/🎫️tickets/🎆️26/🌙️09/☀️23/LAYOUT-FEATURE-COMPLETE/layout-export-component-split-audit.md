# Layout export-component split audit

## Existing command and authority boundary

The current Layout app already has a distinct export tool-job seam; it is not a monolithic synchronous UI action.

* `✏️s/🔌️plugins/📏️layout/.../✏️editor/📤️export-tool-job/🦀️.rs` owns `LayoutExportToolPayload` (`LayoutExportRequest`, `ArtifactOutputChunks`, completion) and `LayoutExportToolJob`.
* `.../✏️editor/🎥️media-export-job-and-factories/🦀️.rs` owns the media export job and both export factories.
* `.../✏️editor/🧵️retained-command-factories/🦀️.rs` mounts the retained command/tool factories into the app.
* `.../✏️editor/⚙️engine/📤️export/🦀️.rs` owns deterministic resumable export planning and format dispatch.
* The typed `export-pdf`, `export-svg`, and `export-png` command nodes are host-facing selectors. DXF, DWG, STEP, IDML and package selectors explicitly return `layout-export-job-only`, proving that the authority for those formats is already the export job rather than the ordinary mutation handler.

`LayoutPlayApp::default` in `.../✏️editor/🕹️layout-play-app/🦀️.rs` installs the host-provided package text fonts on `InstanceOpen`, before story shaping. A split export service must therefore receive the same admitted package-font asset capability; it must not reach for a Hub or invent a second font source.

## Minimal schema-first contract

The smallest new contract is an app-owned `LayoutExportService` component module with one reserved tool operation, not a second editor app:

```text
ExportRequest {
  documentSnapshot: LayoutSnapshot wire,
  kind: LayoutExportKind,
  pageSelection: PageSet,
  parentDocumentId: bounded string,
  canonicalBaseRevision: 32-byte digest,
  preflight: optional bounded JSON
}
ExportReply {
  metadata: LayoutExportMetadata,
  chunks: bounded ordered output chunks,
  completion: terminal status + loss diagnostics
}
```

The schema must reuse the existing `LayoutExportRequest`, `LayoutExportKind`, `ArtifactOutputChunks`, `ArtifactToolCompletion`, `MAX_LAYOUT_EXPORT_OUTPUT_BYTES`, page-selection and revision/digest validators. The service receives an explicitly admitted package-font asset and an export capability; it never receives an ambient Hub URL or a mutable editor authority. Original document custody remains with the editor caller until the existing retained close ladder settles.

## Exact source boundaries

Move only the implementation closure currently behind `LayoutExportToolJob` and `LayoutExportJobFactory` into the new component. Keep these in the editor component:

* Layout model, mutations, UI windows and Preview rendering.
* The host action selectors and the retained original snapshot/output handoff.
* The request adapter that turns the editor’s document authority into the schema above.

The export component owns `layout-engine-export`, export planning, `layout-io`, and the production PDF/PNG/STEP/XML/ZIP/IDML/drawing translator closure. Its descriptor declares exactly one export tool and its package-font asset dependency. SVG’s current production status must be decided from the actual descriptor/IO owner before inclusion; it is only a dev dependency in the inspected Layout IO manifest.

## Migration-free delivery sequence

1. Define the neutral request/reply schema and fixtures alongside the existing export-tool wire fixtures; assert byte limits, page selection, revision identity, cancellation and terminal close.
2. Publish the export component descriptor/receipt/bridge through the existing component describe pipeline. Do not alter the editor guest receipt.
3. Add the export component as a prepared browser module in the catalog. `preparedAppBootCatalogV1` already requires exact descriptor, guest URL, dependency closure and activation-event parity; use that contract rather than a hard-coded module URL.
4. Keep the existing Layout static page and Layout host module unchanged. On an export action, the editor requests the admitted export module through the existing component/module activation path, passes the schema request and package-font capability, then drains the returned `ArtifactOutputChunks`.
5. Add an independent browser/catalog fixture proving boot closure excludes export-only modules, then exercise blank/Preview with no export module and PDF/SVG/PNG (plus existing formats) with the export module loaded. Compare existing output bytes and loss diagnostics.

This preserves the current no-Hub static-site dependency: the site still boots the prepared Layout module and only adds a catalog-admitted export module on demand. No legacy adapter or migration is needed; the existing export tool wire contract is the schema source for the new component boundary.

No source or build artifacts were modified.

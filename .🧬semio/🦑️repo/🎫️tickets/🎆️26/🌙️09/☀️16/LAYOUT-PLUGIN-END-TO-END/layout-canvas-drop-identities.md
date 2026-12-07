# Layout Canvas Drop Identities

Native image drops now require the admitted command operation and derive link and frame identifiers through `entity_id` with separate `canvas-drop-link` and `canvas-drop-frame` keys. Catalogue placements reuse only the exact existing link in the operation's own document and create an operation-derived frame. Preview exits before requiring command authority. The native artifact dialect, reference, empty initial path, and optional preview image remain as before.

The focused fixture contains three document/seed pairs and six expected IDs independently generated and checked with Python `hashlib.sha256`; all six passed. Rust tests now construct direct views with `ArtifactView::with_operation`, check missing operation and seed refusal, same-document reuse, foreign-document rejection, Preview no-op, and retained native payload fields. The Rust suite was not run and a lightweight pinned rustfmt check was cancelled when it queued behind active memory-intensive jobs. No browser build or run was started.

## Linked catalogue browser journey

`editor-linked` checks the stock linked-image rendering and SVG. The separate `editor-linked-placement` mode physically drags the same stored link from its catalogue transfer handle to Blueprint. It verifies one fresh frame with all original frame IDs preserved, then checks the two SVG images both carry the original proxy bytes. It uses the managed command download listener, preserving the actual app route and failure text. Node syntax and the managed plan passed. The browser run still needs a successful publication. Packaging genuine source files remains a separate proof.

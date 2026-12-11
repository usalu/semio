# Layout Page Original Receiving — 2026-12-10

The typed original receiving chain now includes actual Page, ParentPage, Layer, Frame, LayoutBounds, LayoutRect, PageMargins, PageColumns, PageOverride and LayoutDrawingMember. The framework already supplies an owned ArtifactChild receiving cursor; the member retains its declared child identity and target with no materialized child payload.

Neutral parent/page fixtures cover layers, rect/text/image frame variants, overrides and a real drawing reference. Authored native tests encode those actual types as framed Pack records, drive OriginalSnapshotRecordReceiving with paid turns, compare the reconstructed typed values and pay their retirement. Another test closes partial Page owners at four cut points. Independent SQLite checks matched the page, frame and child-reference fixture. Rust tests were not run; no native build was started.

These are standalone Page and ParentPage record reads, not yet a complete LayoutSnapshot or a selector over its actual parent Pack. Snapshot dictionary and artifact-link owners, remaining styles and a retained pair job still need integration; the guest original query remains fail-closed.

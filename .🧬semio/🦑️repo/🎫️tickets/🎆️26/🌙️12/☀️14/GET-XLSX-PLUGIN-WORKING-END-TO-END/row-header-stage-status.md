# Physical row header stage

The neutral contract now has optional `TableProps.row_headers` and `TableRowProps.header` fields, schema metadata and generated TypeScript, field visitor ordinals, native JSON projection, builder methods, retained text accounting, strict typed wire, and explicit Rust literal defaults. The opt-in is table-wide so the track remains stable for empty and changing windows. The React table uses a 64-pixel sticky leading track, adjusts track width and frozen offsets, preserves compact indices and adds rowheader and corner columnheader roles. The neutral fixture describes visible physical rows 1 and 3 with row 2 hidden; Rust serde and React Testing Library tests consume it.

The feature is incomplete. The WGPU stage now reserves and paints the leading gutter, shifts and clips cell and frozen-column geometry, rejects gutter pointer picks, and projects rowheader accessibility nodes. Its keyboard path continues to address data cells by compact ordinal. The table window kit and Base XLSX viewer/editor now author both fields from the projected physical row number. The WGPU changes have not been compiled or run; full qualification is outstanding. A local typecheck and two remote focused test-file calls were cancelled after remaining pending without results; no test pass is claimed. Capacity friction was reported as blocker g1-m11-947.

The integration declares `row_headers` on the table and sets `header` from the physical row identity on each materialized row, without parsing keys. Validate the WGPU stage with the neutral fixture, including empty windows, both inline directions, frozen and scrolling bands, pointer picks, keyboard navigation and editable children; fix any discrepancies. Run the end-to-end fixture against both renderers.

The native test now checks the header track against Taffy and checks rowheader projection, glyph painting and pointer exclusion. These tests are written but have not run.

AccessKit 0.25 provides dedicated `RowHeader` and `ColumnHeader` roles: https://docs.rs/accesskit/0.25.0/accesskit/enum.Role.html.

The table fixture path now resolves from the Interpreter entry. The actual React table and pick suites passed 58 Testing Library/jsdom cases in `20261227T163044056Z-93407-f59cup`, including authored header labels and guard geometry. WGPU and the managed browser release remain pending. A follow-up audit identified missing platform bounds on synthesized native header accessibility nodes.

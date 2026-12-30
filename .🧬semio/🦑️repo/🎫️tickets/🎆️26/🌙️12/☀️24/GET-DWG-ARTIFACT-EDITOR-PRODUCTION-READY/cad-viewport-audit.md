# Paper-space viewport creation gap

Creating a sheet through Sheets and Blocks produces an empty layout with no viewport: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧭️edits/📄️layouts/🦀️.rs` explicitly sets `active_viewport_handle = None` and `viewport_handles = Vec::new()` (lines 89–90). The editor's drawing tool list contains no viewport tool and its sheet panel offers sheet naming, order and deletion, but no viewport creation or scale controls (`✏️editor/🕹️interaction/🦀️.rs` line 33; `✏️editor/📌️panels/🦀️.rs` lines 649–671).

Repro: create visible model geometry, add a new sheet, switch to it, and try to place a scaled model view. The new sheet is empty and the UI has no command to create a viewport, so a model view cannot be composed on that sheet.

Add a neutral fixture for creating a sheet, drawing a viewport rectangle, setting scale and locking it, then saving and reopening with the viewport linked to the layout. An independent DWG reader should verify viewport entity and layout membership; a rendered fixture should verify visible model geometry. Extend `✏️editor/🕹️interaction/🧪️tests/🦀️.rs` for the interactive sequence. Source-derived; no desktop or compiler run was performed.

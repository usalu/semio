# ISO 16757 port direction editing

[ISO 16757-5:2025 §5.5](https://standards.iteh.ai/catalog/standards/iso/11cac163-1770-4de9-b913-b5642ae60766/iso-16757-5-2025) uses port positions and directions. The connection-ports window already displayed both and allowed position changes, but did not expose the existing direction-component mutation path. It now renders separate x, y and z direction inputs in editable surfaces with English and German labels. The existing read-only view, coordinate summaries and selector-safety guard are preserved.

The language-neutral fixture exercises three distinct components, including a negative and a non-unit direction. The added in-crate test checks the bilingual rendered controls and applies each corresponding document command; it has not been run while consolidated native jobs are active. `verify-iso16757-port-direction-ui.py` compiled the actual production path function and compared its three output selectors against SQLite `printf`; all three matched. This witness validates paths only, not the browser rendering or command dispatch. `repo limits` reported no over-limit crate; the editor test unit is near at 3357/4000 active lines.

This change edits the single existing port placement; the independently defined symbolic and shape placements required by the standard remain unmodelled and unverified.

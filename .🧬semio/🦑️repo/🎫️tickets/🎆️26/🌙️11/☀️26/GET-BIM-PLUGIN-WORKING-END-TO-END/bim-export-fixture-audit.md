# BIM Export Fixture Oracle Checks

- Sheets SVG: standalone lxml/Shapely oracle passed the committed three-sheet room fixture, including page sizes, clipping windows, geometry and measurement table.
- Sheets PDF: standalone pypdf oracle passed the committed room PDF, including page counts, sizes and extracted sheet titles and numbers.
- glTF: standalone three.js 0.182.0 GLTFLoader oracle passed the committed house and components fixtures against their measurement tables, including scene geometry, counts, bounds and volumes.
- BCF: standalone lxml/NumPy archive audit passed three topics. `bcf-snapshot-check.py` additionally compares the authored issue titles, status, priority, labels, authors, assignees, comments, camera and section with the independent archive report. Selection and isolation are checked for counts, not IFC GUID identity. Both passed.

These are checks of existing committed outputs, not proof that the current Rust exporter reproduces them. No fixture or product changes were needed. The Python oracles ran in a ticket-generated isolated Python 3.12 environment with lxml 6.2.1, Shapely 2.2.0, NumPy 2.5.5 and pypdf 7.2.0; the environment was removed after use. The BCF snapshot check used the environment directly after repo capacity admission stalled, as authorized. No Rust build was run.

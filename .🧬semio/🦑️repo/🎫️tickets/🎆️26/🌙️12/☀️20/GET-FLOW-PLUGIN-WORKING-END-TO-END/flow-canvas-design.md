# Flow canvas design: zoom levels, layout, interaction, speed

Binding for the canvas agents. It applies to every plugin that uses the directed graph engine; nothing in it is specific to Flow.

## Findings that led to this (22 Dec 2026, from reading the code, not yet seen in the browser)

- Six levels exist, but text size restarts at every level (about 20.6 px to 11 px at zoom 1.5), so it jumps.
- A port label gets `20 × zoom × 0.88` pixels, 14 to 26 px, so most labels become "…".
- Nodes are 40 units wide whatever they contain. Nothing prevents overlapping nodes or labels.
- Rust estimates text width from the byte count, the browser measures it; the two disagree, worst for umlauts and emoji.
- Everything is painted on every frame, visible or not, and all labels are rebuilt.
- Largest zoom is 32, 8 or 32 depending on the path.

## 1. Principles

1. **The footprint of a node never changes with zoom.** Only its content does. Nothing moves when the level changes.
2. **Text size is one continuous function of zoom:** `px = clamp(14 × zoom, 11, 20)`. Nothing smaller than 11 px and nothing larger than 20 px is ever drawn. Secondary text is `max(11, 0.85 × px)`.
3. **Labels choose, they are not cut.** Each label has ordered candidates (full name, name, abbreviation, icon). The first that fits is drawn; the last always fits. "…" is allowed only for text a person typed.
4. **Width is measured once**, with one table of glyph advances used by both the engine and the browser. A mismatch is a test failure.
5. The size of a node follows from its content at the *lower* edge of the Normal level, the tightest case; so it fits at every higher zoom.
6. Zoom range is 0.05 to 8 on every path.

## 2. Layout of a node (world units)

- Row 18, header 22, padding 8, gap between columns at least 12, port handle radius 5 on the edge.
- Width: the larger of header (icon 16 + 6 + name) and widest left label + gap + widest right label, plus padding; at least 72, at most 220. Beyond 220 the next shorter candidate is used.
- The header with icon and name is inside the node, not floating above it.

## 3. Levels

| level | zoom | drawn |
|---|---|---|
| Minimap | below 0.40 | node as a solid block in its category colour; error, running and selected clearly different, also without colour (outline, hatch); wires 1 px; titles of clusters and frames at 11 px where they do not collide |
| Overview | 0.40 to 0.60 | icon centred, 14 to 24 px; status badge; wires in type colour |
| Compact | 0.60 to 0.80 | icon and name (or abbreviation); handles as plain dots |
| Normal | 0.80 to 1.50 | header, port abbreviations, the control of input nodes (slider, switch, text, choice) |
| Detail | 1.50 to 2.75 | port names, the current value beside each output, item count of lists, the error text in the node |
| Micro | from 2.75 | full names, value type and cardinality, default, one-line summary, larger value preview |

- Between two levels, contents cross-fade over 0.05 zoom on both sides. While a wheel or pinch gesture runs, the level stays and settles after it, without a jump in text size.
- Every widget kind has its own drawing at every level: operator, slider, note, image, variable, preview, action, export, cluster, function call, loop, artifact read/create/update, colour, date. A cluster shows its boundary ports and, from Detail on, a small picture of its inside.
- Texts come in English and German from the translations of the operator.

## 4. No overlap

- Inserting, pasting, or a node that grows places it at the nearest free position (distance 16). Dropping a node onto another moves the dropped node to the nearest free position, in the same undo step.
- Automatic layout works for the whole graph or the selection, keeps the order of the columns, and never overlaps.
- Wires leave horizontally and run behind nodes; a wire never crosses the text of the two nodes it connects.
- Floating controls (minimap, buttons, search) never cover the selected or focused node: the view moves.

## 5. Interaction

- Two-finger scroll pans, pinch or Ctrl/Cmd + wheel zooms proportional to the movement about the pointer; a mouse wheel zooms.
- Keyboard: plus and minus zoom, 0 fits everything, Shift+0 fits the selection, arrows move focus, Alt+arrows move the node, Enter opens the value or cluster, Escape goes back, Delete removes, Ctrl/Cmd C, X, V, D, A, Z, Shift+Z, G (make cluster), Shift+G (dissolve), F or / (search and insert), Menu key or Shift+F10 (context menu).
- Copy and paste carry nodes, wires and values as text, also between documents.
- Clusters: make from selection, open (with a path bar to go back), rename, dissolve. Wires at the boundary become its inputs and outputs.
- Dropping a wire on empty space opens the search with only the nodes that fit. Dragging a connected end reconnects it. Dropping a node on a wire inserts it.
- Values are edited in the node: slider with exact number entry, switch, text, choice, colour.
- Errors: text in the node from Detail, on hover or focus at lower levels, and in the list of problems that leads to the node.

## 6. Accessible

- Nodes, ports and wires are in the accessibility tree (a hidden list kept in step with the canvas): name, kind, value, state, connections.
- Visible focus at every level. Text contrast at least 4.5:1, graphics 3:1, in light and dark. Dimmed is not below 3:1.
- Labels are translated, never raw ids. Reduced motion switches the cross-fade off.

## 7. Speed

- 60 frames per second while panning, zooming and dragging with 2,000 nodes and 4,000 wires; a slider change is visible within 16 ms for the node itself. 10,000 nodes stay usable.
- Only what is visible is painted: a spatial index over nodes and wires, kept up to date by change. Text layouts are cached by content and size. Labels are rebuilt only when they change.
- A benchmark exists for 200, 2,000 and 10,000 nodes at every level, and a test fails when frame work grows with the invisible part of the graph.

## 8. Proof

- **Layout check:** the engine reports every drawn text and control as a rectangle with its size. For a set of graphs with all widget kinds, German and English, light and dark, at 40 zoom values from 0.05 to 8, the test demands: no two rectangles overlap, all text is 11 to 20 px, all text is inside its node, nothing is an empty "…". The same check runs in the browser against the real measured text.
- **Pictures** of every widget kind at every level in both themes, looked at by a person or an agent before it counts as done.

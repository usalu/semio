# Text and grouping journeys

The p1 Chromium text journey passed creation, undo and redo, saved Unicode content, and double-click editing. The test now waits for the Text tool and the actual canvas text overlay before typing, and commits explicitly with the platform modifier plus Enter.

The p1 grouping journey passed selection of two shapes, grouping into one top-level group, a group move with visual undo and redo and a saved-document change, and ungrouping back to two layers. The old expected count treated nested children as top-level layers. Its final selection now clicks the exposed part of the moved shape because the export command panel covers the previous target.

Focused reports are under generated/j-text-5 and generated/j-group-4. No product defect was established by these cases.

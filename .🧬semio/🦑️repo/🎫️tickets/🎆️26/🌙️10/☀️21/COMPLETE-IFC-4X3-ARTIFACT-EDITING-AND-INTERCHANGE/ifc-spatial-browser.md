# IFC4.3 model hierarchy

The model hierarchy indexes project contexts and occurrences through native aggregation, nesting and spatial containment. The browser presents 64 entries per page, keeps a selected entity pinned in the regular inspector, and updates the current branch after rename, authoring, undo and redo. Invalid relationships and cycles remain navigable because the index admits only a single parent per object. It is built on demand with progress and cancellation.

- Frozen r41 lacks a model hierarchy (`20261227T073846555Z-72132-4krplt`).
- The r42 browser and index suite passed in `20261227T074245592Z-81844-ghblpq`. The neutral index vector checks shared-parent priority, wrong-typed edges, cycles and cancellation. The browser suite checks IFC-authoring history, keyboard selection and German pagination across 132 entries.
- Independent WebIFC read the project → site → building → storey path as #7 → #12 → #13 → #14 and both walls #21 and #36 as members of the storey (`20261227T074215127Z-81046-u5t5p4)).
- German mobile axe passed with the hierarchy open at 390 px (`20261227T074314485Z-82759-3q0d1n`).

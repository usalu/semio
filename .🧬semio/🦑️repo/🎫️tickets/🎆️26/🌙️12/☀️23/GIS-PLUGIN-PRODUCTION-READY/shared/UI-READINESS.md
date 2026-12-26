# GIS UI readiness audit

Static source review; no mounted UI, screen reader, keyboard, mobile, or cross-platform testing was performed. Findings are limited to the inspected panel implementations and inference presentation.

## Findings and recommended changes

1. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:218`: `.take(EDITABLE_PROPERTY_ROWS)` silently hides editable properties beyond 16, yet the same inspector offers adding more at line 235. Expose all eligible properties using the framework tree window mechanism, with the full count and offset, and test that a property beyond the first window can be viewed, edited and removed.
2. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️terrain-data/🦀️.rs:86`: each imported feature list silently stops at 16 while its heading reports the full count. Use `TreeWindows` and `window_section` with the full list and test access to later entries; the separate artifact tree already uses windowed groups.
3. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs:50`: the map feature tree presents only raw IDs despite the inspector supporting editable labels. Show a nonempty feature label with ID as secondary description, falling back to ID, and test named and unnamed rows. Preserve the raw ID as the selection key.

## Accessibility observations

The inference panel `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/💡️inference/🪟️presentation/🟦️.tsx` includes localized text, live status, labelled progress and ordinary buttons. Static inspection cannot establish keyboard behavior, announcement quality, contrast or focus behavior across mounted hosts; exercise those in both supported locales and the React and WGPU hosts.

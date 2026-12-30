# Native Ink widget overflow audit

Read-only source audit; no runtime execution or build. This covers the retained WGPU path, not a browser qualification.

## Producer comparison

Poll 📊️poll/🦀️.rs:152, Code 💻️code/🦀️.rs:92, and Chart 📈️chart/🦀️.rs:329 emit scrollable options, body, and points boxes with keys but no region on those boxes. Their other descendants may have regions. Table 📊️table/🦀️.rs:82 emits a scrollable regionless table preview, but accepts a real NoteBlockNode::Table.

Checklist ✅️checklist/🦀️.rs:111 gives its scrollable items box a region. Kanban 🗂️kanban/🦀️.rs:151 gives each scrollable column a region and also gives the scrollable columns row one. All paths here are under ✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🔨️modules/🧩️widgets.

The native painter 🖋️ink-canvas-render/🦀️.rs takes the preview layout path only for kind widget. It instead paints kind table directly with draw_ink_table, proportionally dividing available height among all rows. That path does not install preview overflow; table preview metadata alone cannot make native tables scroll. Exact runtime projection and readability remain untested.

## Maintained event and layout owner

Under 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu, 🖋️ink-canvas-render/🧩️ink-preview/🦀️.rs records overflowing boxes by their key and bounds when natural flow exceeds available space. This does not require a region. The painter stores these bounds per host and block; ink_scroll_region clamps a per-key offset. Thus, for an actual painted overflowing widget preview and accepted hit, a non-zoom vertical wheel delta can move Poll, Code, Chart, Checklist, and Kanban preview boxes even if the scrolling box lacks a region. This is conditional on actual overflow, pointer hit, and paint/event delivery; it is not observed runtime proof. Kanban's row uses the same scalar wheel delta for its horizontal layout, and boundary behavior and input devices need verification.

✒️ink-canvas-model-state/📋️ink-clipboard-camera-and-wheel/🦀️.rs rejects navigator and out-of-surface events but does not check either block lock or ink.interactive before attempting preview scrolling. The interpreter forwards scene scroll to this function. Non-zoom wheel deltas scroll a hit overflow box when possible; otherwise they fall through to camera movement. Mouse notches classified as zoom (unshifted integral vertical delta of at least 100), and modifier zoom, bypass preview scrolling. Viewer scene construction uses noninteractive Ink; the source path therefore permits wheel scrolling there, provided the event reaches the surface. No actual viewer event delivery was run.

Keyboard behavior is different. ✒️ink-canvas-model-state/⌨️ink-surface-keys/🦀️.rs rejects noninteractive viewer scenes before widget keys. On an interactive scene it routes a single selected widget to ink_widget_key_into, whose Tab/Enter/Space/Escape and Alt-arrow handling navigates or operates regions; it has no preview-scroll key operation. Although ink_preview_regions projects a scroll key for a region-bearing scroll box, this key is not consumed by that widget keyboard handler. Its filtering also excludes top-level container regions from keyboard traversal. Locked blocks are not filtered before widget key dispatch, but there is still no keyboard scroll operation; this audit does not establish whether selected locked descendants can perform edits.

## Concrete native gap and boundary

A viewer with a sufficiently tall Poll option list is a reproducible source scenario: the preview layout can retain an overflowing options box, but ink_surface_key_into rejects the viewer before dispatch and there is no other preview-scroll keyboard handler in the inspected Ink renderer. A keyboard-only viewer cannot use that route to reveal clipped options. On an interactive locked Checklist the region-bearing items box also lacks a scroll key handler, so attaching a region in browser producers alone does not solve native keyboard scrolling. A native surface change is independently required: route a non-mutating scroll action to a generation/host/block/key-validated retained overflow owner, including viewer and locked preview access, and preserve editing and camera shortcuts. The concrete accessibility/focus design and horizontal/nested behavior need separate design and tests; no Rust was changed here.

The native Table branch is an additional separate limitation, not evidence that the regionless Table preview is consumed by that branch. No browser, Rust build, wheel simulation, keyboard run, or fresh release proof was performed.

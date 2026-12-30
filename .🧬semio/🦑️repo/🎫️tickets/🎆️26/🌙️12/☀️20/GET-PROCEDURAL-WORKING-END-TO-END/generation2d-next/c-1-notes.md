# 🎯️ c-1: refresh scope by declaration (patch only)

`c-1-refresh-scope.patch`, `patch -p1 -F0` at the root, on stack A + the whole `apply-b.sh` list, before `c-3` and `c-4` (order of `generation3d-next/apply-c.sh`). `apply-c.sh --check` passed on 23 Dec with c-1, c-3 and c-4. **Nothing compiled or run**; `rustfmt` parses the three new Rust files and the patched `retained-commands` (pre-existing trailing whitespace only), `owner-and-io` and `refresh-scope`; the other edits were checked by reading.

## Mechanism (one place: `📜️declaration/📨️emission/🎯️ui-touch`)

A command states a `UiTouch`; the app states which bodies show which part (`UiSurfaces`); `Emit::declare_ui_touch` turns both into `ui_scope`. An emission that writes no store touches nothing unless the route reports `changed_outside` (evaluation moved, drawing page arrived, generation transient). A command without a row is a fault, never a full refresh. `UiTouch::APP` is the only way to ask for `Full`.

Parts: `selection`, `view`, `camera`, `graph`, `parameters`, `preview`, `app`. `camera` is beside the five asked for so that panning the graph does not rebuild the preview.

## generation2d

- Tables and surfaces: `✏️editor/🎯️refresh-scope`. Every route exit declares: session commands, stepped paste, generation commands, flow tick, flow resolve (one exit), contributions, drawing import, export, `handle`, small paste.
- Pointer and wheel: scope `None`. Interaction verbs: hover `None`, select / clear / select all = the graph window and the artifact and inspection panels.
- Flow tick refreshes only when `eval_json` or `status_json` differ from the last tick of that target (`rendered_evaluations`); a reply intake refreshes nothing.
- `slider_gesture_ui_scope` and its law are gone (the table covers it).
- Kept `Full`: reserved (media) import, `setActiveExample`, `setContributions` (catalogue). Framework verbs (cut, undo, redo) keep the framework's scope.

## Counter and laws

`UiRefreshCount { refreshes, full, window_bodies, panel_bodies }` is the Rust seam c0 asks for. The browser counterpart is c0's `ui.render <body>`: a hover sweep must add 0, one slider change `preview.build` = 1 (not measured).

`✏️editor/🎯️refresh-scope/🧪️tests`: every `TOOL_JOB_IDS` entry has exactly one row (`Generation2dCommand`), scopes equal the language-neutral fixture, hover asks for 0 refreshes; `ajv` oracle test beside it.

## Opt-in for generation3d (not done)

Exported by `semio_plugin`, no new Cargo dependency:

```rust
pub struct UiTouch(u8); // NOTHING SELECTION VIEW CAMERA GRAPH PARAMETERS PREVIEW APP; const fn and(self, Self) -> Self
pub struct UiTouchRow { pub command: &'static str, pub touches: UiTouch }
impl UiTouchRow { pub const fn new(command: &'static str, touches: UiTouch) -> Self }
pub const FLOW_EDITING_UI_TOUCHES: &[UiTouchRow]; // nodeGraphEdit moveMediaNode addWidget removeWidget connectMediaPorts reorganize nodeGraphViewport setClusterView flowEvalTick flowEvalResolve setContributions
pub fn ui_touch_of(tables: &[&[UiTouchRow]], command: &str) -> Option<UiTouch>
pub struct UiSurfaces { pub window_bodies: &'static [(&'static str, UiTouch)], pub panel_bodies: &'static [(&'static str, UiTouch)], pub utilities: UiTouch, pub tools: UiTouch, pub engagements: UiTouch, pub measures: UiTouch, pub labels: UiTouch }
impl UiSurfaces { pub fn scope(&self, touched: UiTouch) -> UiDirtyScope }
impl<M, C, D> Emit<M, C, D> { pub fn writes_state(&self) -> bool; pub fn declare_ui_touch(&mut self, surfaces: &UiSurfaces, touches: UiTouch, changed_outside: bool) }
pub struct UiRefreshCount { pub refreshes: usize, pub full: usize, pub window_bodies: usize, pub panel_bodies: usize }
impl UiRefreshCount { pub fn record(&mut self, scope: &UiDirtyScope) }
```

3D adds `GENERATION3D_UI_TOUCHES`, `GENERATION3D_UI_SURFACES`, a `generation3d_declare_ui_touch` at its route exits, `ArtifactEditor::interaction_scope`, and the catalogue law. Check first which 3D bodies paint hover (then hover touches them) and that no shared row is too narrow for 3D (`moveMediaNode`, `reorganize` = `graph` only).

## Open

- Not verified in a host: that no framework decoration of a panel tree needs the hover refresh that is now skipped.
- A stale 5 s page deadline still counts as a page reply and rebuilds the preview bodies; c-3 changes that route and can report whether anything changed.
- Views that render history or operation state outside their own patches (utilities rail) are refreshed only for `view`.

## Review (23 Dec, reading only; nothing compiled)

Fixed in the patch:
- Compile: `semio_plugin` re-exports by an explicit list, so `UiTouch`, `UiTouchRow`, `UiSurfaces`, `UiRefreshCount`, `FLOW_EDITING_UI_TOUCHES`, `ui_touch_of` were unreachable; added to `🔌️plugin/🦀️.rs`.
- `setActiveExample` with an unchanged selected generation wrote nothing and declared `None` although it swaps the document: `writes_state` now counts `LoadDocument` and `LoadOperationDocument` (law `a_document_swap_refreshes_everything`).
- The unretained `handle` route declared `None` for `setContributions`: it now passes `changed_outside`.

Checked by reading: the 27 rows equal the command list after `apply-b.sh`; render inputs of each body against its parts; a reply intake declares nothing and relies on the run's next tick (digest compare).

Still open: whether the run ticks after every last reply is read from `next_preview_eval_hop`, not run; the history panel is assumed to refresh from the framework's history patch.

## Constraint from 3D (patch 406)
406 adds `UiTouch::VIEWPORT` (the last free bit) to this file and relies on `ui_touch_of` taking the first match (3D table listed first). Keep both in any revision. Shared rows for slider, nodeGraphViewport and setClusterView are wider than 3D needs.

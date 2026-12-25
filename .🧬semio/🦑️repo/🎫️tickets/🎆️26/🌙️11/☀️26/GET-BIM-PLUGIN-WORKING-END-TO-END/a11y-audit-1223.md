# ♿️ BIM editor: accessibility and language audit (2026-12-23)

Audit by reading only. No browser, screen reader, tsc, dev server, typecheck or test ran, so behaviour claims are inferred from source. Contrast ratios are computed from the default token values with a throwaway script (WCAG 2.2 formula, `color-mix(in oklab)` for the level surfaces). Custom user themes and the `mono` theme were not computed. No source was edited.

Path roots:

- `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`
- `U` = `🧰️framework/🔨️modules/🖱️ui/🧱️elements`
- `CSS` = `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css`
- `B` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`

## A. Shell matters to fix

### A1. High: every surface is two tab stops, the first one dead and with no visible focus

- `E/🗣️Interpreter/🖼️surface-views/🟦️.tsx:184-211` (`SurfaceAccessibilityShell`) puts `role="application"`, `tabIndex=0` and `outline-none` (`:197`) around every surface. It handles only Enter and Space, and only when the node has an `activate` binding.
- The host inside is focusable again: `E/📐️Canvas2dHost/🟦️.tsx:72-80` and `E/🌐️World3dHost/🟦️.tsx:243-270` (`tabIndex={0}`, `role="group"`).
- The keys work only when the event target is the inner element (`World3dHost/🟦️.tsx:249`, `📐️Canvas2dHost/🎯️keyboard-cursor/🟦️.tsx:72`). On the outer stop, arrows do nothing.
- Fix: one focusable element per surface that carries the name, the keys and a visible focus line.

### A2. High: canvases announce a generic name, not their window

- Rust sends a localized name per surface ("Floor plan"/"Grundriss", "Section"/"Schnitt", "Sheet"/"Blatt", "Model view"/"Modellansicht"). `try_label` stores it in `accessibility.label`, and only the outer shell of A1 gets it.
- The inner hosts, where focus is useful, use `useLabel("ui.host.canvas2d")` (`Canvas2dHost/🟦️.tsx:29`, "Drawing"/"Zeichnung") and `useLabel("ui.host.viewport3d")` (`World3dHost/🟦️.tsx:94`, "3D view"). Plan, section and sheet are indistinguishable.

### A3. High: tables are wrapped in `role="application"`

- The same wrapper (`surface-views/🟦️.tsx:193`) applies to `SurfaceKind::Table`, which is the BIM schedule and family windows. In application mode a screen reader's table and browse navigation is off.
- Fix: use `role="application"` only for drawing surfaces.

### A4. High: element ink fails AA text contrast in light

`text-element` (`CSS:1201`, colour from the per-level formula at `CSS:1135-1190`) is used for ordinary text: tree rows (`U/🌳️Tree/🎨️chrome/🟦️.tsx:48,54,119`), control-tree labels (`U/🌳️Tree/🕹️control-tree/🟦️.tsx:229,257`), table headers and rows (`U/📊️Table/🟦️.tsx:30,502`), menu items (`U/📋️MenuItem/🟦️.tsx:15`), inputs (`U/✏️Input/🟦️.tsx:291,484`), tabs (`U/📑️Tabs/🟦️.tsx:242`), window controls (`U/🗂️WindowChrome/🟦️.tsx:195,507,519`).

| Level | Light element ink | Dark element ink |
|---|---|---|
| base | 3.54 | 4.88 |
| window | 3.63 | 5.07 |
| pane | 3.71 | 5.20 |
| panel | 3.79 | 5.25 |
| dialog | 3.88 | 5.24 |
| menu | 3.95 | 5.17 |

- Light needs 4.5 and fails at every level. `gray` on the `--panel` token (`#c9c8bd`) is 2.34.
- `THEME_CHROME_CONTRAST_PAIRS` (`🎨️styling/🌓️theme/♿️contrast/🟦️.ts`) has no element-ink pair, so no test catches it. Add the pair, then darken the ink.

Other token results:

| Pair | Light | Dark | Verdict |
|---|---|---|---|
| foreground on base / panel / muted | 17.28 / 11.42 / 16.24 | 17.28 / 13.12 / 16.32 | pass |
| muted-foreground on base / panel / muted | 8.37 / 5.53 / 7.86 | 6.37 / 4.84 / 6.02 | pass |
| muted-foreground on menu level | 5.40 | 4.42 | dark just below 4.5 |
| dark ink on primary / on active-hover | 5.36 / 6.30 | 5.36 / 6.30 | pass |
| foreground on hover fill | 4.88 | 5.09 | pass |
| focus stroke on all surfaces | 3.34 to 5.18 | 4.60 to 6.63 | pass (3:1) |
| normal border on all surfaces | 3.04 to 4.71 | 3.39 to 4.88 | pass (3:1) |
| primary as a graphic on panel level / `--panel` | 2.50 / 2.13 | 4.46 / 4.07 | light below 3:1 where primary alone carries state |

Canvas inks are already corrected for the surface (`E/📐️Canvas2dHost/🖋️ink/🟦️.ts:52`, `legibleInk`), so no finding there.

### A5. Medium: notices vanish while being read

- `E/🏛️ShellHost/🎚️shell-model/🟦️.tsx:65-73`: info notices close after 4 s, warnings and errors after 10 s.
- `E/🏛️ShellHost/🍞️transient-notice/🟦️.tsx` offers a `<details>` list (import and export reports) inside that notice. I found no pause on hover, focus or open list (WCAG 2.2.1). Verify, then pause or keep report notices until closed.
- The close button's focus target disappears with the timer, so focus can drop to `body`.

### A6. Medium: indeterminate pulses ignore reduced motion

`animate-pulse` without `motion-safe:`: `E/🧵️TaskManager/🟦️.tsx:732`, `U/📊️Table/🟦️.tsx:630`, `U/🕸️Diagram/🟦️.tsx:92`. `E/🗣️Interpreter/🔤️display-views/🟦️.tsx:221` does it correctly.

Honoured already: border clocks, introduction demos and icon animations (`CSS:1481,1817,1872`), the 3D view-fit flight (`E/🌐️World3dHost/🔍️view-fit/🟦️.ts:38`), tool-run traces.

### A7. Low

- Context menu: `U/🖱️ContextMenu/🧭️navigation/🟦️.tsx:95-120` does not handle Tab, so focus can leave an open menu. Focus return is correct (`U/🖱️ContextMenu/🟦️.tsx:134-143`).
- Window tabs: every close button has the same name ("Close window"), as has every focus button (`U/🎨️Canvas/⚓️dock/🟦️.tsx:164-189`). Include the tab title.
- Languages other than German fall back to English through `locale === "de" ? … : …` (17 places), for example `E/🏛️ShellHost/🍞️transient-notice/🟦️.tsx` (`shellReportNoticeV1`), `…/🔀️surface-switch/🟦️.ts:172`, `…/🖱️shell-actions/🧭️input-funnel/🔲️fit-graph/🟦️.ts:23`, `E/🏛️ShellHost/🏁️operation-settle/📥️handoff/🟦️.tsx:37`, `E/📌️ChromePanels/⌨️settings-keybindings/🟦️.tsx:119`, `E/🎥️VideoRenderHost/🟦️.ts:49`. This breaks "no default language" once a third language exists.
- `E/🏛️ShellHost/👥️presence-scope/🌐️browser/🟦️.tsx:132-133`: English-only "Scoped presence browser shell".

### Checked, no finding

- Dialog: focus trap, Escape, initial focus and focus return (`U/💬️Dialog/🟦️.tsx:440-460`).
- Window tabs: `tablist`/`tab`, roving tabindex, arrows, Home, End (`U/🎨️Canvas/⚓️dock/🟦️.tsx:76-150`).
- Trees: `tree`/`treeitem`, roving tabindex, `aria-selected`/`aria-expanded` (`U/🌳️Tree/`).
- Tables: sort buttons with `aria-sort`, keyboard row activation, steppers as `spinbutton`.
- Notices use `alert`/`status` with `aria-live`.
- 3D view: arrows, +/-, context-menu key and a localized description.

## B. Rust texts and matters for the other team

### B1. English-only or unmapped messages

- `B/✏️editor/🎮️commands/📥️import-model/🦀️.rs:47`: `bim.import.unreadable` has no entry in `B/✏️editor/📢️fault-notices/🦀️.rs`.
- `B/✏️editor/🎮️commands/🔭️create-view/🦀️.rs:47`: `bim.view.parent-missing` has no entry either.
- `B/👁️viewer/🦀️.rs:146-269`: the viewer registers no `fault_notices`, so `bim.model.viewer.*` and its other refusals are English only.
- IFC import notes are English `format!` strings (36 `notes.push` sites in `B/🚪️io`, mostly `📥️import/🏗️ifc/`), for example `🦀️.rs:86`, `🏛️spatial/🦀️.rs:184`, `👪️groups/🦀️.rs:44,54`. Use coded notes like the export side.
- `📥️import-model/🦀️.rs:50` sends the notes with no title line. The shell treats the first line as the heading, so with two or more notes the first note becomes the heading and the count is one short.

### B2. English inside property values and table cells

- `B/✏️editor/🧩️entities/🔤️field-codecs/🦀️.rs:53-57`: "storey top", "roof", "slab", "ceiling" (shown by field tables `🧮️field-tables/🦀️.rs:175,188,203`; the parser at `:139` expects the English words).
- Same file `:167-171`: "rect … x …", "circle", "i … web … flange", "custom", "family". `:215,236`: "none".
- `B/✏️editor/🧩️entities/🤝️coordination/🦀️.rs:124-129`: "camera … m", "section box", "… isolated".
- `B/✏️editor/👥️presence/🦀️.rs:197-200`: "Type Line", "Look Through", "Move To Storey", "Claim Workset". Localize them if history or activity lists show them (not verified).

The `app_labels!` block has an English and a German cell for every row; identical pairs are ordinary German words or symbols. Panel tabs and surface names are localized. `surface_name` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs:910`) takes exactly `en` and `de`, which is framework API to change when a third language arrives.

### B3. Keyboard access on the 2D canvases

- BIM publishes neither a `keyboardCursor` nor an `outline` meta record, so plan, section and sheet do not get the shell's keyboard cursor or element listbox.
- Drawing by keyboard is covered by BIM's own `mod+arrow` and `mod+enter` bindings (`B/✏️editor/🧵️gestures/🦀️.rs:38`) and typed input.
- Picking a particular element by keyboard only works through the outliner panel. Publishing the `outline` record would fix it (`E/📐️Canvas2dHost/🌳️outline/🟦️.tsx:30`).
- `mod+arrowleft/right` is browser history and `mod+arrowup/down` page scroll on macOS. Check that the shell suppresses them while a gesture is active (not verified).

## Not covered

Runtime tab order, screen reader output, 200 % zoom, forced colours, touch targets, the wgpu target's accessibility tree, and the icon-only names of every tool button (they rely on `ChromeControlHint`, `U/💡️ChromeControlHint/🟦️.tsx:76-84`).

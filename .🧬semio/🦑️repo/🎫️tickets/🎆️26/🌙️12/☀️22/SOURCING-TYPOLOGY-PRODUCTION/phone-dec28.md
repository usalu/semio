# 📱️ Phone layout, 28 December (`phone`)

Edits in S26 (`/Users/ueli/t/s26`) only; TypeScript, TSX, CSS and JSON fixtures. Build looked at: `http://127.0.0.1:6398/`. Build with these changes: `/Users/ueli/t/site/s26-phone` (current guest), served on 6399 while checking, server stopped.

## Was, is

All five defects were still present in the 6398 build.

| # | Was | Is (seen at 375x812 with touch) |
|---|---|---|
| Window tabs | five bare icons, each with Close and a drag handle of about 22 px | icon and name, 44 px high and at least 44 wide; Close (44x44) on the shown tab only; no drag handle; strip scrolls sideways and keeps the shown tab in view; English and German |
| Panel | blank sheet until a tab was picked | opens on the last used tab, else the first; reopening returns to it |
| "Grid: updated" | 47 px band over Details and Curated | stands in the free part of the footer with Show, covers nothing, no layout shift; the live region stays in place; the tab keeps its dot |
| General settings | app id, controller, plugin, merge policy among the settings | one closed group "Developer" / "Entwicklung" at the end; reveal delay stays with General (it is a user preference) |
| "Actions" chip | scrolled content ran under it and beside it | a scroll host with top clearance is clipped there (`clip-path`), so nothing runs under the chip row |

Decisions: the drag handle is left out on phones because window drag is a no-op there (`startTabDrag: mobile ? noopDrag`). The notice is not made brief, because the footer had room for it.

Desktop 1600x1000 and tablet 768x1024 against 6398, pixel comparison at rest: 1 differing pixel each. After scrolling Details they differ, which is the clipping.

## Files (under `🧰️framework`)

- `🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/⚓️dock/🟦️.tsx`: phone tabs, `tabStripScrollDelta`
- `🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css`: phone strip rules replace the equal-share rule
- `🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/🟦️.tsx`: `openingPanelTabSelection`
- `🔨️modules/🖱️ui/🧱️elements/📐️Layout/🟦️.tsx`: the phone panel opens on content
- `🔨️modules/🖱️ui/🧱️elements/🚧️WindowContentDeadLine/🟦️.tsx`: `windowContentClip`
- `🔨️modules/🖱️ui/🌐️i18n/⚙️configuration/🟦️.ts`, `🧱️elements/📚️I18n/🟦️.tsx`: `ui.settings.tab.developer`
- `🛍️products/💻️os/…/🏛️ShellHost/`: `🔔️hidden-updates/🟦️.tsx` (returns the notice), `📋️panel-hosting/🟦️.tsx`, `🔶️core/🟦️.tsx`, `🟦️.tsx` (footer item)
- `🛍️products/💻️os/…/📌️ChromePanels/⚙️settings-general/🟦️.tsx`: developer group

## Tests

- New `🎨️Canvas/🧪️tests/📱️phone-chrome/🟦️.tsx` with `🧫️fixtures/📱️phone-chrome/🔣️.json`, registered in the UI Vitest config. Red first (16 of 18), then green.
- `🎨️Canvas/🧪️tests/tab-targets.test.tsx`: the equal-share case now states the scrolling strip.
- Updated `🔔️hidden-updates/🧪️tests`, the ChromePanels component test, and `⚙️settings-general-layout` fixture (new `developer` key; `tree` unchanged for the wgpu law).
- UI run `phone-chrome tab-targets shell-a11y shared-border dock-content footer-chips drag PanelTabBar landmarks close`: 168 of 169, the one being the old equal-share case updated afterwards (then 21 of 21).
- OS run `ChromePanels settings-general-layout settings-and-marketplace hidden-updates app-navbar maximize-resync host-accessibility shell-reveal`: 98 of 104.
- UI run `owned-locale Canvas Layout PanelTabBar WindowContentDeadLine translation-totality`: 712 of 725.

## Second round: chips, tablet strip, the failing tests

- Phone: "Actions" and "Utilities" are 44 px high (en 70x44 and 69x44, de 76x44 and 83x44); the row a phone window keeps free at its foot follows (`var(--layout-touch-min)`).
- Tablet 768x1024: every tab shows its whole name; a strip that is too narrow (Preview 161/218, Grid 161/198) scrolls sideways.
- Desktop 1600x1000 at rest against 6398: 1 differing pixel; chips stay 24 px.

BASE comparison: all 19 tests and the elements they read were unchanged from BASE, except `⚙️settings-general-layout` (fixture changed by the first round, in another key). All 19 are older than this task.

| Test | Cause | Fix |
|---|---|---|
| 5 `app-navbar` | harness passes no `loadedPlugins` (role chip) and no `resolvedCommands` (file buttons) | harness passes both as empty lists |
| `settings-general-layout` value column | fixture states a fixed column; the Tree sizes it between the token floor and 60 % (`🌳️Tree` component test) | fixture states the current template |
| icon hover animations | 43 icons had no hover rule (product fault) | 41 rules taken from the shared tree's block, `chart-column` and `funnel` added |
| Panel stack clips / cap reserves its height; panel chip-cap (2) | `🖼️Panel` did not pass `capReservesHeight` (product fault) | `capReservesHeight={!stripOnly}` and the two `WindowChrome` cap classes, as in the shared tree |
| Window pane toggles; utility bar folds (2) | expected a disabled Utilities button; the tree hides it without utilities (`corner-room.test`) | expectations: no button. The window code is unchanged |
| 4 `GhostProvider` | ghost session starts and ends with the next frame; tests read at once | the shared tree's test block (`waitFor`) |
| Tree slider width | old three-column template | current two-column template |
| Tree content slots, guide wrappers, control-tree folder (3) | branches carry `role="group"` (ARIA) | expectations include the role |

Also changed: `🪟️Window/🧪️tests/corner-room.test.tsx` (phone foot row), `📱️phone-chrome` (chip and tablet rules).

Runs: whole UI project 1960 of 1962; shell suites `ChromePanels settings-general-layout settings-and-marketplace hidden-updates app-navbar maximize-resync host-accessibility shell-reveal` 104 of 104.

## Open

- 2 more UI failures outside the 19, unchanged from BASE, left as they are because the shared tree already has other CSS for both: `SharedBorderRow/wrap` (the test does not expect `max-width: 100%`), `ShellScope` popover contrast 4.25:1 in light (a real accessibility fault; the shared tree uses `--element-ink`).
- **For the merge:** the shared tree's `🪟️Window` still shows a disabled Utilities button (contradicts `corner-room.test` and the two updated expectations), and its `🌲️branch` has no `role="group"`. S26 equals BASE in both files, so a plain three-way merge takes the shared versions.
- The wgpu shell (Rust) still lists the developer rows under App and General.
- No type check (not allowed in this task).

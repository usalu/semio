# Monorepo interface review

The Used Harmonium detail now gives the model the first screen. Its inspector owns scale, representation, style and drawing viewpoint. The model toolbar owns camera, zoom and reset. The desktop and phone layouts were visually inspected in Chrome.

| Area | Changes and checks |
| --- | --- |
| [Staffage](staffage.md) | Detail, archive, compare, playground, playback, navigation and display controls. |
| [Shared controls and OS](shared-interfaces.md) | Shared navigation, dialogs, popovers, buttons, form controls and OS screens. Includes narrow and right-to-left layouts. |
| [Teaching and product interfaces](product-interfaces.md) | Course, Presentation, Volleyball, Play and Mit Bestand. Includes the inventory of noninteractive material. |
| Hub Admin | Mobile spaces reveal actions on expansion. Overview and observability use two-column figures on phones. Refreshing a finished event feed replaces its rows. Continuations append. Completed rebuilds show one outcome. Control names and event dates follow the selected language. |
| CAD | Each enumeration has one clear action. The editor reveals the last response on demand and keeps diagnostics visible. The floating panel respects its available width. |
| OS media and 3D | The media scrubber, timing and selection fields reflow with the pane. Native sliders use the active accent. Connection previews, voxel previews, neutral attraction lines and vortex markers use the scene palette. Authored object colors take precedence over neutral defaults. |
| Repository tools | A running task exposes its ready URL on its opening action. The overview offers cancellation while discovery is active. The web coordinator landing uses the semio palette and typeface, resolves English and German, and points to the terminal dashboard and the implemented server health route. The previous two web links had no corresponding coordinator routes. |

## Verification

The Hub Admin component suite passed all 25 tests. A production build of the admin frontend was opened in Chromium at 320 × 640, 844 × 390, 768 × 1024 and 1440 × 900. All seven overview figures fit at every size. The five CAD panel regressions passed in isolation. The complete CAD renderer suite could not import its generated spatial-kernel WebAssembly binding.

The coordinator passed its three language-negotiation and navigation cases. The targeted TypeScript project reported one unresolved spatial-kernel import, the same generated WebAssembly binding that the complete CAD suite requires. The binding producer was stopped after its project graph exceeded the local planner memory allocation and split into smaller batches. No binding was produced for the test run.

The OS media transport and World3d modelling suites passed all 58 checks, including a real Chromium media playback test. The repository terminal ready-address test command exited successfully on a fleet worker.

The native approval dialog now wraps its decisions and scrolls the request list. A focused Rust check compiled its production geometry and verified all nine actions in a three-request queue remained reachable. Full native package and shell integration tests remain unverified after the dependency build was stopped.

The shared controls passed fifteen viewport and direction cases across Chromium, WebKit and Firefox. Staffage passed seven Chromium viewport sizes from 320 × 568 to 2560 × 1080, including 720 × 720. Tests used emulated viewports. Physical devices, native Windows and Linux, assistive technology, and every combination of application state and browser engine were not independently exercised. The full Play and Demonstrator OS-shell journeys stopped before browser startup because generated catalogues and activation outputs were missing. Their card interactions were verified directly.

## Additional files

- `🌎️hub/🔨️modules/🛡️admin/🧱️elements/🛡️AdminApp/🟦️.tsx`
- `🌎️hub/🔨️modules/🛡️admin/🧱️elements/🔑️AdminSession/🟦️.tsx`
- `🌎️hub/🔨️modules/🛡️admin/🧱️elements/📰️EventsPage/🟦️.tsx`
- `🌎️hub/🔨️modules/🛡️admin/🧱️elements/📃️DocumentsPage/🟦️.tsx`
- `🌎️hub/🔨️modules/🛡️admin/🧱️elements/🙋️UsersPage/🟦️.tsx`
- `🌎️hub/🔨️modules/🛡️admin/🧱️elements/🏠️OverviewPage/🟦️.tsx`
- `🌎️hub/🔨️modules/🛡️admin/🧱️elements/🏛️SpacesPage/🟦️.tsx`
- `🌎️hub/🔨️modules/🛡️admin/🧱️elements/📊️StatTiles/🟦️.tsx`
- `🌎️hub/🔨️modules/🛡️admin/🧱️elements/📚️I18n/🟦️.tsx`
- `🌎️hub/🔨️modules/🛡️admin/🧪️tests/🛡️admin/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎯️marquee-and-bridges/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🌪️vortex-markers/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎬️MediaTransportHost/🟦️.tsx`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/📋️repl-panes/🟦️.tsx`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🎛️repl/🟦️.tsx`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🎨️style/🟦️.ts`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🧪️tests/🧱️repl-aside-frame/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/📋️panes/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🔬️unit/🔗️open-ready/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/📊️dashboard/🟦️.tsx`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🖼️shell/🟦️.tsx`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🖼️shell/🎨️.css`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🧪️tests/🌐️landing/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🧪️tests/🧫️fixtures/🌐️landing/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🧪️tests/🎚️config/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/📦️packages/🟦️typescript/📋️project.json`

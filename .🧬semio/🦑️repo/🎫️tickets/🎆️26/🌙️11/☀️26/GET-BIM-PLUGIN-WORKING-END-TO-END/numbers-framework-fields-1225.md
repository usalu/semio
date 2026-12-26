# 🔢️ Framework number fields read and show the author's language, 25.12.

Tree: `~/.frz/ccy`. **No Rust was compiled or run. No vitest, no type check, no browser.**

U = `🧰️framework/🔨️modules/🖱️ui`, W = `U/🎯️targets/🧊️wgpu`, R = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, E = `R/🧱️elements`, S = `E/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`.

## The shared parts
- React: `U/🔨️modules/🔢️number-field` (hooks `useUiNumberLocale`, `useNumberRefusal`) and its pure half `🧮️text` (shown text, typed text, tuples, quadruples, spinbutton attributes, "waits for Enter" rule), both on the one reader. New element `U/🧱️elements/🔢️NumberInput` (program text in and out). Exported from `@semio-tech/ui` (`./locale/number`, `./modules/number-field`, `./elements/NumberInput`) and `@semio-tech/ui-react`.
- Rust: `semio_ui_locale::{shown_number, number_refusal}` next to `read_number`; the retained node carries `WidgetState.number_locale`, written by the sync pass.
- Words: `ui.common.number{Ambiguous,Unfinished,Invalid,Unread}` in EN and DE. Without a language a refusal is the quoted text only.
- Law: `U/🌐️locale/🔢️number/🧪️tests/🧫️fixtures/🔣️fields.json`, read by the node law, the Rust reader law and the React shell law.

## Every number field found
| Field | Now |
|---|---|
| React `Stepper` | text + `spinbutton`; shows and reads the author's language; refusal with the text kept; arrows, page keys, Home/End, +/- and IME |
| React `Slider` value entry and readout | same; arrows in the entry step the draft |
| React `Input type="number"` | removed from the `Input` type; all four users moved (below) |
| Interpreter number `Input` (`✍️input-views`), blur-committed and continuous | localized; continuous fields keep the author's draft while focused; program number dispatched |
| Interpreter decimal quadruple | read and shown in the author's language, sent dot-decimal |
| Interpreter `Slider`, `numberStepper`, unit readouts | through the elements; readouts localized |
| Declarative controls (tool options, sun and similar shell panels): number input, quadruple, slider, stepper | `NumberInput`, a quadruple field, the elements |
| Staged args / dialog number and vector fields | reader, localized, spinbutton |
| Staged stepper, slider, dial | through the elements |
| Window measures (`WindowMeasureNumber`, sliders), engagement controls | through the elements; the measure commits the latest value (a ref, since a held German point applies on blur) |
| Settings: operation reveal delay, theme strokes, radii, opacities, alpha, geometry metrics | `NumberInput` (lists are tuples: German `1,5; 2`) |
| Table stepper cell and read-only number cell | reader and localized; refusal shown (screen-reader alert and title) |
| NodeGraph exact slider entry, operator number editor | reader, localized, refusal |
| Terrain measure coordinates | reader in the author's language |
| Gumball typed value during a 3D drag (React and wgpu) | only changed: `7.` / `7,` is unfinished, no longer 7 |
| wgpu retained `Input` number, `NumberStepper`, `Slider` readout, paint, accessibility | Rust reader and `shown_number`; keyboard law unchanged; arrows now also step a slider readout draft |
| wgpu dialog number, axis and slider fields | reader, localized (`ChromeDialogRequest.number_locale`) |
| wgpu theme editor numbers and alpha | reader, localized (`ThemeNumber::parse/as_text` take the language) |
| wgpu immediate `InputMeta` commit (widget kit, scene tables) | reader; the seeded program text stands unchanged |
| wgpu accessibility DOM mirror | spinbutton is a text input (was `type=number`) |

Values sent to programs stay dot-decimal everywhere.

## Not done, or weaker than asked
- **wgpu does not hold a German point**: a change-per-keystroke field applies `1.0` on the way to the refused `1.000`. React holds it until Enter or blur.
- **wgpu dialog fields show no refusal words**: an unreadable draft stays on screen and stages nothing, as before.
- wgpu immediate-kit inputs (scene tables) still display program text; the dead `stepper_metas` paths still parse dot-decimal.
- Gumball typed value: German `1.000` still reads as 1; its pending text shows a point. It has no language on the lock.
- wgpu operation reveal delay (`framework_set_operation_reveal_delay`) and `staged_number` parse program text only; a German `7,5` typed there changes nothing.
- React terrain measure still shows its own one-line "invalid" message, not the two readings.
- Read-only numbers other than those above (schedule totals, gesture readouts, media time) are unchanged. The course product's own guess field is not a shell field and was not touched.
- Generated `🤖️generated/🟨️.js` boot bundles still hold the old mirror until rebuilt.

## Run
- Node law of the field (6/6) and of the reader (11/11).
- `rustfmt` parse of the edited `.rs`; TypeScript parse (no types) of every edited `.ts`/`.tsx`.
- `lock-new-packages` then `lock-strict` on `.`, `🧰️framework`, `✏️s`, `🌎️hub`: 0 missing, 0 undeclared.
- Crate limits of the touched crates counted by `#[path]`: all under 262144 bytes; `semio-ui-retained-tree-tree` is 247364 bytes and 4701 raw lines (I added 2 lines; raw lines are not the repo's "active lines").

## Not run
Every Rust build and test, the new Rust law, the React shell law (`U/🧱️elements/🔢️NumberInput/🧪️tests`), all vitest suites, type check, browser. Test updates made by reading (`input[type="number"]` to `input[role="spinbutton"]`, `min/max/step` to ARIA, string values, locales in the node-graph fixtures); more may fail, above all wgpu mirror and accessibility projection laws and Input/Stepper tests.

## Changed files
New: `U/🔨️modules/🔢️number-field/{🟦️.ts,🧮️text/🟦️.ts,🧮️text/🧪️tests/🟦️.ts}`, `U/🧱️elements/🔢️NumberInput/{🟦️.tsx,🧪️tests/🧩️component/🟦️.tsx}`, `U/🌐️locale/🔢️number/🧪️tests/🧫️fixtures/🔣️fields.json`.

U: `package.json`, `🌐️i18n/⚙️configuration/🟦️.ts`, `🧱️elements/{📚️I18n,✏️Input,🎚️Slider,🪜️Stepper}/🟦️.tsx`, `🎯️targets/⚛️react/📚️component-exports/🟦️.ts`, `🌐️locale/{🦀️.rs,🔢️number/🦀️.rs,🔢️number/🧪️tests/🦀️.rs}`, `🌳️retained/🌳️tree/🍃️nodes/🧩️node-model/🦀️.rs`, `📖️stories/🎭️window-measures-tree/🧪️.story.tsx`, `🧪️tests/{🎯️engagement-story-interaction/🟦️.ts,🧪️conformance-corpus/🦀️.rs,🔬️targets-wgpu-input-engine-unit/🦀️.rs}`, tests of `✏️Input`.

W: `⚡️events/{🦀️.rs,🧮️control-commit-rules,🧭️event-model-and-focus,✍️drag-scroll-and-edit-api,⌨️widget-keyboard-and-commit,🖱️accessibility-and-pointer-dispatch}`, `♿️accessibility`, `🖌️paint/{🔄️interactive-state-sync,🎨️node-painting-with-driver/🎛️control-nodes,…/🎚️slider-stepper-and-progress-nodes}`, `⚙️engine/🔬️introspection-queries`, `🪀️widgets/🧰️kit`; `Cargo.toml` of events, events-commit, widget-kit, hosting; the four `Cargo.lock`.

E: `🗣️Interpreter/{✍️input-views,🎛️declarative-controls}`, `🛠️ShellHelpers/{🎚️measure-controls,🪟️window-panes/📝️staged-args}`, `📌️ChromePanels/{⚙️settings-general,🎨️settings-theme}`, `📊️Table`, `🕸️NodeGraph/{🖼️dag-overlays,🎛️operator-inputs,🎛️operator-inputs/🖱️editors}` with their fixtures and tests, `⌨️flow-keys` fixture and test, `🗺️WorldTerrainLayer/📏️measure` and `🪧️panel`, `🌐️World3dHost/🔐️gumball-lock/🟦️.ts` (no pointer handling touched), tests of `🗣️Interpreter` and `🛠️ShellHelpers`.

S: `🖐️pointer/{🖱️pointer-input/♿️access-and-routing,⌨️keyboard-and-palette/🔎️pump-activation}`, `🎚️chrome-state/{🗨️chrome-overlays-and-tour,🎨️theme-file-import-and-accessibility}`, `🗨️view-overlays/💬️chrome-dialog-and-tooltips`, `🕹️input/{💬️chrome-dialog-and-tooltips,🎨️theme-file-import-and-accessibility}`, `🎛️prefs/🎨️theme-file-import-and-accessibility`; the theme section law in `E/🐚️Shell/🧪️tests`.

Also: `R/🎯️targets/🧊️wgpu/♿️accessibility-mirror/🟦️.ts`, `R/🧪️tests` (gesture lane, action panel), `♾️infinite/🌍️world/🧩️components/🔐️gumball-lock/🦀️.rs`, the play acceptance and two time-travel testing helpers (selector only).

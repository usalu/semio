# CAD browser acceptance battery

Location: `✏️s/🔌️plugins/📐️cad/🧪️tests/⏪️time-travel/` (schema `🧬️schema/🔣️.json`, witness matrix `🧫️witness/🔣️.json`, scenario `🟦️.ts`, offline contract `🧪️contract/🟦️.ts`). It follows the norm and puzzle time-travel scenario layout and drives the real app with Playwright through the existing time-travel harness (`@semio-tech/framework/time-travel/testing/*`). Serves on `http://127.0.0.1:6020/?plugin=cad` (ports from the generated playground catalog).

## Coverage (each locale: en, then de)

| Step | Verdicts |
| --- | --- |
| 1 boot | `cad-surfaces-mounted` (shape, building, energy, structure-classic panes mounted) |
| 2 shape Box (`primitive.box`) | session started from the localized label (Box / Quader) typed into the Action line; `preview-visible-before-commit` (engagement preview lane non-empty while hovering every pick); `committed` (mesh/instance count grows); `undo-reverts-commit` (mod+Z restores counts) |
| 3 shape Move (`transform.move`) | pre-select object; same verdicts, commit = instance pose / mesh head changes, undo restores it |
| 4 building Place Column | same, new object |
| 5 energy Construct External Wall | same, new object (typed `2Points` option, two picks, height entry) |
| after steps | `console-free-of-errors` for the locale (harness console capture, benign list applied) |

Not covered: the structure-classic pane has no shipped interaction asset (only mounting is asserted), and the wgpu renderer.

Offline contract (`bun:test`, no browser, no server): matrix validates against the schema under the independent Ajv oracle, negative cases rejected, ports equal `playgrounds.json`, each family asset exists with en and de labels and the matching id, step numbering matches the families.

## Commands

- Contract only (light, safe now): `repo test-file "✏️s/🔌️plugins/📐️cad/🧪️tests/⏪️time-travel/🧪️contract/🟦️.ts"`
- Full acceptance once :6020 serves: `repo run @semio-tech/cad-cad-rs:test-browser-acceptance` (target added to `🗿️artifacts/📐️cad/📦️packages/🦀️rust/📋️project.json`, dependsOn `@semio-tech/framework-os-dev:activate-cad-react-prototype`)
- Equivalent direct form: `repo ./📜️script.ts verify time-travel --activated --scenario ✏️s/🔌️plugins/📐️cad/🧪️tests/⏪️time-travel/🟦️.ts --renderer react --locales en,de` from `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript`

## Caveats

- Pick positions are pane fractions (x >= 0.5, the Actions panel covers the left side), taken from the earlier probe runs; Move's pre-select tries four candidate spots.
- Chrome copy (Action placeholder, Actions toggle) is read from `uiChromeTranslationBundles` (`@semio-tech/ui/i18n`) per locale: de is `Aktion` / `Aktion oder Wert` / `Aktionen`, en `Action` / `Action or value` / `Actions` (`🌐️i18n/🧩️content-hosts/🟦️.ts`); interaction labels come from the asset JSON `label.native`. The contract test pins that en and de differ.
- Activation dependency resolved from the authoritative source `playgroundActivationTargetV1` (`🧑‍💻dev/♻️activation/🎯️target/🟦️.ts`): `@semio-tech/framework-os-dev:activate-<variant>-<renderer>-<profile>` over the generated playground catalog, which lists variant `cad`. The sealed graph was not available (`repo show targets`: no sealed generation, inference at 109 of 1117), so it is source-resolved, not graph-resolved.
- The console verdict uses the public `consoleRows` (type `error`), minus the harness's dev-serve noise; the harness's own hard-fault list is not in the public SDK entry.
- Contract test result: `repo test-file` on the contract file, 6 pass, 0 fail, exit 0.
- Not run against :6020 (as instructed).

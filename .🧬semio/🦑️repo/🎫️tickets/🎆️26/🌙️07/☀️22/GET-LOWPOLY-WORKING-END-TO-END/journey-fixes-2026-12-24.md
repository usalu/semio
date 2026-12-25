# Journey findings, 24 December 2026

E = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`
R = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`
U = `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎬️Scene`

| Finding | Cause | Fix |
| --- | --- | --- |
| Rotate ring orbits | The ring is picked only on its 0.01 tube; the journey aimed at radius 0.976 of 1.06 | `U/🔩️gumball-handles`, `U/🕹️gumball`, `U/🎯️gumball-pick`: invisible grab band 0.06 that yields to any handle under the pointer; journey aims at the ring |
| Scale box orbits | Journey: `grip` used the object origin, the gumball is drawn at `gumballTarget` | `lowpoly-journeys.ts` |
| No vertex or edge pick | The surface mesh stopped every click and hover, also when it took nothing | `R/🌐️World3dHost`: surface yields in vertex/edge mode, hidden components are skipped, thresholds are 10 px and 8 px |
| Paste refused | `SetActiveObject` in a paste; the framework paste job has no config lane | `E/…/🗑️object/📋️clipboard` |
| Fill "completion-unconfirmed" | Retained contract granted 1 work unit per step, a fill unit is one pixel: 65 536 turns against a 30 s watchdog. Not a legitimate refusal | `E/✏️editor/🧵️retained-commands`: 4 096 units; fill takes the selected object |
| Loop cut, typed line | Digit keybindings (`1` to `4` granularity) took the typed value during an open operation | `R/🏛️ShellHost/⌨️gesture-keys` |
| `typed-transforms` | `engagementSubmit` never emptied the line | `E/…/💬️engagement` |
| `view-standard` | Journey: published projection is a string | `journeys/modeling.ts` |
| `german-panels` | Journey: tree row checked without waiting | `journeys/scene.ts` |

## Open

- The framework paste and cut jobs publish no config lane, although `paste_emit` documents one; other editors that emit config there are refused too.
- `paint` commands other than fill still resolve the active object from the config, not the selection.
- Why the window's own engagement-key handler did not claim the digit is not established; the shell rule no longer depends on it.
- This replica lacks `R/🌐️World3dHost/🧱️instance-layers/🧩️merged-layer/🟦️.tsx` (present on g1-m17); the page needs it.
- Added to `frozen-sync.txt`: `U`, `R/🏛️ShellHost/⌨️gesture-keys`.

## Tests

Run and passing: `U/🎯️gumball-pick` (3), `R/🌐️World3dHost/🧪️tests/🧩️component/{component-pick,line-hit,authored-edge}` (4), `R/🏛️ShellHost/🧪️tests/⌨️gesture-keys` (35). Written, not compiled: object clipboard, staged (`a_fill_under_the_contract_fuel_publishes_within_a_few_turns`, `a_fill_targets_the_selected_object`, `a_taken_line_is_emptied_and_an_unknown_one_stays`).


# Native test triage, package semio-s-artifact-bim-model-editor-tests (28/29.12.)

All changes are in `/Users/ueli/.sbct/next`. Paths below are relative to `A` =
`✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`; `E` = `A/✏️editor`.

## Product defects

1. **Duplicate, Copy to storeys and Paste worked only once per document.** The framework's authoring seed is `authoring-seed-<hex>`; `IdMint::seeded` kept its first 8 alphanumeric characters, so every command had the seed `authorin`. The second copy minted the same ids and was refused ("the clipboard could not place the elements"); two authors could also mint the same ids. Fixed in `E/🧰️kit/🦀️.rs`.
2. **The history panel could not edit twelve kinds of step.** The input reader refused their payload schemas: option labels missing (set-project-info language; set-tag, set-schedule, set-family, set-annotation-style), no label on set-view colour fill and area scheme, an undeclared widget on set-wall-profile, a reference widget on an object in create-line-style, -scope-box, -keynote, -foundation-type and -terrain. Fixed in the schema JSON files under `A/🧬️schema/🧬️mutations`.

## Triage

| Test | Verdict | Evidence | Change | Result |
|---|---|---|---|---|
| demand_tests: background job, render/pointer path, outliner, first plan render | harness | UI arena needs a registration; every lent tree must be retired before it closes | `FixtureUiArena`, rendered `ComponentTree`s retired | pending ed5 |
| demand_tests: the other five retirement aborts | harness | owner handles dropped with a warm inference session; the real close ladder (alias retirement) retires them | `law_instance` closes the sessions; no owner the real ladder misses was found | passed in the combined run |
| split cached preview | outdated test | rebuilt demo has four walls | the test adds its sixth wall | passed |
| refresh: stand-in in an open plan | outdated test | demo has no slab | house example | passed |
| refresh: narrow refresh (armWallProfile) | outdated fixture | wall-profile is a section tool and is refused elsewhere on purpose | table rows use section and sheet | passed up to copyToStoreys |
| refresh: narrow refresh (copyToStoreys) | product defect 1 | duplicate earlier in the same law | `IdMint::seeded` | pending ed5 |
| the same elements are copied again (new) | law for defect 1 | | `E/🧪️tests/🔬️unit` | pending ed5 |
| pointer move, static records | outdated test | a tool cursor record is now in the overlay lane | compares the static lane byte for byte | passed |
| engagement reuses the preview inference | outdated test | a fresh handle never reports empty before it is closed | asserts nothing computed before, nothing computed again | passed |
| command ids cover the roster | outdated test | 28 new commands | rows added; dev-dependency on the project-commands crate | passed |
| fault codes have notices | outdated fixture | 75 more registered codes, all with English and German | fixture and `🐍️.py` include the underlay table (the script passes) | passed |
| window kinds take arm/escape/enter/submit | outdated test | a window without the tool refuses it on purpose | asserts the refusal there | passed |
| history edit inputs resolve; history edits end to end | product defect 2 | refused schemas listed above | schema JSON | passed |
| page requests read one prepared scene | harness | retirement abort | `law_instance` | passed |
| picked model file above 64 KiB (new, requested) | harness | importModel is an app command, not an action | `act` uses the endpoint of the declared verb | pending ed5 |
| data::tests (two, properties) | probably collateral of the poisoned arena, not proven | they failed only in the run in which the demand laws broke the arena | none of their own | pending ed5 |

## Other changes

- `E/🗃️io-and-retained-commands/🦀️.rs`: `bim_command_maximum` is `pub` so the law can read it.
- `E/🧪️tests/🧰️fixture/🦀️.rs`: `act`; `E/🧪️tests/🧰️fixture/🏗️model/🦀️.rs`: `LawInstance`, `law_instance`.

## Counts

- Start: 49 passed, 20 failed, 1 ignored.
- Last full run (all3): 62 passed, 8 failed, 1 ignored.
- Final run (ed5): pending.

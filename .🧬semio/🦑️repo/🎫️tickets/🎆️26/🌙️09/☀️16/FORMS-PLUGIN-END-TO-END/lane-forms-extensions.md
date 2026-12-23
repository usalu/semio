# Lane forms-extensions

`S` = `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any`, `P` = `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural`.

## Audit findings, checked in source
| Finding | Verdict |
|---|---|
| procedural is the only producer of `forms.questionKind` | confirmed |
| a contribution that fails to decode is dropped silently | confirmed |
| the first match wins whatever its plugin | confirmed |
| without a producer the question shows "Extension unavailable" | confirmed |
| found in addition: a new `buildingComponent` question has no `exampleId`, so the provider only answered "Unknown learning example" | fixed |
| found in addition: a failed preview read the same as a cancelled one | fixed |
| found in addition: responses export showed an empty cell for an extension answer | fixed |
| found in addition: Rust `answering::initial_answer` stored an extension question's params as the answer (TypeScript did not) | fixed |

## Delivered
- `S/🧩️extensions/{🦀️.rs,🟦️.ts}`: `question_kind_registry` / `questionKindRegistry`. Strict decode, built-in kinds reserved, lowest plugin id owns a kind, every refusal named. `defaultValueJson` now applies while a question has no `params`.
- `S/✏️editor/🧩️contributions`: localized problem lines (catalogue section and authoring surface), catalogue built from the registry.
- `S/🧩️extensions/📓️contributing.md`: the one way to contribute a kind. Schema `🧬️schema/🔣️contribution.json`, fixture `🧪️tests/🧫️fixtures/🔣️registry.json` (Rust, TypeScript, Ajv, and the procedural crate's manifest test).
- `P`: empty example id means the default program; preview failures say why (example, document, evaluation, geometry) in English and German; import/export buttons and unknown-example text localized.

## Lines changed in other lanes' files
- `S/🧬️schema/📨️response/📊️report/{🦀️.rs,🟦️.ts}`: extension answers as `name: value` pairs.
- `S/✍️answering/🦀️.rs`: removed the extension special case in `initial_answer`.
- `S/✏️editor/📌️panels/🛍️catalogue/🦀️.rs`: problem section.
- `S/✏️editor/🗣️terminology/🦀️.rs`: four labels.
- `S/🧬️schema/🧪️tests/🪶️consumers/🟦️.ts`: two test registrations.
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🟦️.ts`: exports.

## Ran
- TypeScript (`ts-tests.sh ext-final`): consumers 28 pass, 2 fail; answering 6 pass; report 5 pass. The new extension tests pass. Both failures are outside this lane: `change-block-field` fast-check oracle (counterexample `appearance: null`) and `Cannot find module '@semio-tech/forms-js'`.
- Red first: the consumers suite failed on the missing `questionKindRegistry` before it existed.
- Rust: RUSTCHECK

## Not run
- No Rust test was executed (the shared loop only checks). This includes the registry, contribution and answer tests.
- `P` is its own Cargo workspace, which `rust-check.sh` does not cover: written, not compiled, tests not run. Coordinator: please add it to a round.
- No component build, serve or browser journey: mounting the two extension slots, parameter editing, Run/Cancel and the 3D preview are unverified in a running shell.

## Open for other lanes
- responses: `E/🎭️modes/📨️responses/🪟️windows/📊️results` still prints objects as JSON; use `report::answer_text`.
- A provider's preview shows indeterminate progress (a step count), not a fraction.

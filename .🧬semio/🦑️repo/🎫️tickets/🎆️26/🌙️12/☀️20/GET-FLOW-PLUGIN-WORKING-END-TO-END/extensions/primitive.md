# Primitive extension (`primitive.*`)

## Operators (36)

| Group | Operators |
|---|---|
| Values | `number`, `integer`, `text`, `boolean`, `image`, `empty`, `variable` |
| Color | `color`, `colorFromHsl`, `colorFromHex`, `colorParts`, `mixColor`, `lighten`, `contrastRatio` |
| Time | `date`, `dateTime`, `duration`, `parseDate`, `parseDateTime`, `parseDuration`, `formatDate`, `addDuration`, `dateDifference`, `dateParts`, `timeParts`, `weekday`, `calendarWeek`, `durationParts` |
| Convert | `toNumber`, `toInteger`, `toBoolean`, `toText`, `typeOf` |
| Units | `quantity`, `convertUnit`, `quantityParts` |

All have value types, defaults, group, own icon and English and German texts. The extension id changed from `core` to `primitive` (manifest, operator `extension` field, activation key, operator ids, cases, translations), with no alias; channel names are unchanged. `primitive.number`, `primitive.text`, `primitive.boolean` and `primitive.image` now declare their input (`value`, `dataUrl`); the undeclared fallback inputs `number`, `text` and `boolean` are gone.

## Value shapes

`number`, `text`, `boolean`, `image`, `list` and `dictionary` are unchanged. New: `empty`, `color` (`red`, `green`, `blue`, `alpha` from 0 to 1, the scale of draw's `colorR`…`colorA`; draw has no color schema of its own), `date`, `dateTime`, `duration` (`value` in ISO 8601), `quantity` (`value`, `unit`). A whole number is a `number` with an integer atom, not a new schema. Shared JSON schema: `🧬️schema/🔣️.json`.

## Rules worth knowing

- Calendar: proleptic Gregorian, years 0000 to 9999, no clock, at most milliseconds, no leap seconds.
- A duration is calendar months plus exact time, both of one sign. Adding moves months first and clamps to the month end. A date moves only by whole days.
- Difference refuses a mix of date and date-time, or of local and offset date-times.
- Conversions refuse instead of guessing: decimal comma, `yes`, `1.` or a fraction without a rounding rule.

## Tests

- 198 shared cases in `🧪️tests/🧫️fixtures/🔣️.json`; every operator has a normal and an edge case, and a refusal where one exists (`empty` and `typeOf` have none).
- Rust: `🧪️tests/🔬️unit/🦀️.rs` runs the cases through `Registry::dispatch_cold` and checks values, names, icons, defaults and translations.
- TypeScript: `🧪️tests/🧮️oracle/🟦️.ts` recomputes the cases with luxon, d3-color, color-convert, mathjs and Ajv.

## Files

All under `🧩️extensions/🔤️primitive`: `🦀️.rs` (rewritten), `🧱️declaration/`, `🧱️values/`, `🎨️color/`, `📅️time/` (with `📥️parse/`), `🔄️convert/`, `📏️units/`, `🌐️translations/`, `🧬️schema/`, `🧪️tests/`.

## For the core session

- `extension_manifest_json()` and the bundle use `extension_manifest` and `flow_extension_topic`; groups and the `rounding` choices of `toInteger` are translated in `🌐️translations/🔣️.json`.
- The shared schemas keep `module: "core"`: the engine uses that value to skip automatic component operators (`should_auto_register_schema_component`).
- The open `text` schema clash with brep is brep's side to resolve: this `text` is the shared one and was not changed.
- `🧩️component/🔣️.json` and `🛂️.descriptor.semio` still carry `core`; the component build regenerates them.
- The nx project name `@semio-tech/flow-extension-core-rust` is unchanged (`📋️project.json` and `📋️build-owners.json` name it); rename both together if it should follow.
- `🧩️extensions/🧪️tests/🧫️fixtures/🔣️.json` still says `"flowId": "core"` for `primitive`.
- List lifting must leave `primitive.typeOf` (input `input`, no value types) able to name a list as `list`, or a list arrives item by item and it names the items.
- Operators rely on channel defaults being injected before evaluation, which the engine does today.

## Files outside the folder that still name the old id or `core.*` operators

Found by search in `🧰️framework`, `✏️s` and `📋️build-owners.json` (hit count in brackets); not edited.

- `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/📁️cases.json` (2)
- `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧰️context/🦀️.rs` (2)
- `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🪪️content-identity/🔣️.json` (5)
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧪️tests/🧫️fixtures/🔣️.json` (1)
- `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🧪️tests/🧫️fixtures/🔣️typed-relays.json` (2)
- `✏️s/🧑‍💻dev/🌊️flow/🧪️tests/🔌️port-sides/🟦️.ts` (1)
- `✏️s/🧑‍💻dev/🌊️flow/🧪️tests/🧫️fixtures/🔌️port-sides/🔣️.json` (2)
- `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json` (1)
- `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json` (1)
- `📋️build-owners.json` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌉️bridge/🦀️.rs` (9)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌿️vcs/🧪️tests/🔬️flow-vcs/🏁️complete-route-round-trips-and-close-receipts/🦀️.rs` (2)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📤️publication/📡️invocation/🌳️dependency-work/🧪️laws/📁️cases.json` (2)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🌱️seeds/🦀️.rs` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🌱️seeds/🧪️tests/🟦️.ts` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🌱️seeds/🧪️tests/🦀️.rs` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🌱️seeds/🧪️tests/🧫️fixtures/🔣️.json` (3)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🦀️.rs` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests/🔬️unit/🔭️kind-infos-and-test-fixture-hosts/📦️host-support.rs` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests/🔬️unit/🧩️variadic-merge-widget-add-and-wheel-laws/📦️merge-support.rs` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests/🔬️unit/🧰️fixture-session-operators-and-registry-host/📦️registry-support.rs` (5)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests/🔬️unit/🧰️fixture-session-operators-and-registry-host/🦀️.rs` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests/🔬️unit/🧲️port-insertion-cluster-and-collapse-laws/🦀️.rs` (3)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🌿️vcs/🧪️tests/🧫️fixtures/🔣️.json` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🗺️dag-node-conversion/🦀️.rs` (4)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/📁️cases.json` (1)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧾️host/🦀️.rs` (4)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧪️tests/🧫️fixtures/⏳️on-demand-activation/🔣️.json` (2)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/🧪️tests/🔬️unit/🧵️cluster-and-top-level-laws/🦀️.rs` (3)

## Verification

- TypeScript oracle: 2 tests pass, 0 fail (`sh ts-tests.sh primitive <file>`), covering all 198 shared cases and their schema. The one failure was in the oracle itself (basic time format), not in the cases or the rename.
- Rust: not compiled or run; the main session runs the combined build.

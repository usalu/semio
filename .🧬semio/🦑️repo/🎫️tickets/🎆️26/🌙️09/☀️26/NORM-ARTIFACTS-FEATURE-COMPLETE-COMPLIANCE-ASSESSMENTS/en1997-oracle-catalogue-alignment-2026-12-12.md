# EN 1997 catalogue and sparse patch alignment

The catalogue now points to the existing `change-footing-interface` and `change-load-case-precautions` apply fixtures in the exact native `KINDS` order. Each fixture supplies before, mutation, after and outcome documents. The sparse-footings vector continues to submit only `width`; its separate expected normalized value adds the explicitly authored empty `loadCases` delta. Ajv validates the sparse input, and the TypeScript reader must equal that normalized value and reject undeclared fields.

Changed sources: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🔣️.json`, `✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/🌍️sparse-patches/🔣️.json`, and `✏️s/🔌️plugins/📕️norm/🧪️tests/🚆️action-payloads/🟦️.ts`.

Validation: `repo tools exec --light bun -- test './✏️s/🔌️plugins/📕️norm/🧪️tests/🔮️catalogue/🟦️.ts'` passed three tests and 61 assertions (run `20261212T070720911Z-20679-yy1wav`). `repo tools exec --light bun -- test './✏️s/🔌️plugins/📕️norm/🧪️tests/🚆️action-payloads/🟦️.ts' -t 'EN1997 row patches'` passed one test and 12 assertions (run `20261212T070720934Z-20680-fqfkot`).

The catalogue check proves committed vector registration and ordering, not execution by every oracle. The separate Python reference adapter already lists the footing-interface fixture but does not yet list the precautions fixture; no independent execution of that fixture is claimed here. The other existing focused default-projection witness separately checks the empty delta with Ajv.

## Independent Python execution

The EN 1997 adapter now registers `change-load-case-precautions` and its committed apply fixture. Its existing schema-derived edit rules select the footing and load case and identify all three evidence fields. Run `20261212T071028296Z-27550-ivqz8s` invoked the actual registered mutate and inverse handlers for both the footing-interface and precautions fixtures: all four passed their committed before/after and inverse checks. A focused probe also cleared each precaution field individually and verified the other two values remained intact. The probe supplied lightweight stand-ins for the test-host `Adapter` and `Outcome` objects; the adapter, schema projection, addressing, setters and handler assertions were the actual repository implementations.

An initial direct call that omitted `canonical_snapshot` refused the older sparse footing-interface before document because its optional evidence keys were absent. This is not the handler path: the handler first materializes the snapshot schema's explicit null defaults, after which the fixture and inverse pass. No shared oracle engine changes were needed.

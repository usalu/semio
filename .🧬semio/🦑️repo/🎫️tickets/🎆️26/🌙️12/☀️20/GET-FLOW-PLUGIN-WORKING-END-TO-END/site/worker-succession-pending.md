# Worker succession pending-operation regression

The failing >256 counter measured host `turn` request/response crossings. The generated worker now owns a bounded MoreWork drive, and may call the component bridge `poll` repeatedly within a single crossing while the result carries nothing; the original counter therefore cannot measure guest turns. In the instrumented run, the stand-in produced 254 pending polls before the successor, which is an observation, not a normative threshold.

The renewed law checks multiple pending polls all under initial tenure, one accepted succession, one stand-in completion at successor tenure, idle result, and no duplicate completion after a further poll. Guest poll and host crossing runaway ceilings remain. The language-neutral fixture has a schema checked by Ajv, and independent SQLite checks the fixture ordering and tenure arithmetic. The fixture guest is a stand-in and no command page is sent: this is not evidence that an actual product command executed or persisted. Existing funded receipts and normal worker/transport logic run in the test.

Managed Bun run `20261229T221810838Z-63453-fj68mk` passed both the generated-worker and retained-turn succession suites: 22 tests, 214 assertions. Only the test title was clarified after this run. No native compiler or candidate was used.

```sh
SEMIO_TEST_ARTIFACT_DIR="<existing-ticket>/🗑️generated" repo tools exec --light bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧪️tests/🔁️succession/🟦️.ts' './🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🔁️succession/🧪️tests/🟦️.ts'
```

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧪️tests/🔁️succession/🟦️.ts`: `ebb60005a7a410a346839e896204c30897d27f30d954fcdf95586ea3d96bc937`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧪️tests/🔁️succession/pending.json`: `8deb9841ae0ad0d8c9ce53e00808a1623c1f0b7c49e5868eaaca2fd093273917`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧪️tests/🔁️succession/pending.schema.json`: `27d09df337c92f03f758aebc11bbf72532e15ed5bbfe482d78b348ed0177aae8`

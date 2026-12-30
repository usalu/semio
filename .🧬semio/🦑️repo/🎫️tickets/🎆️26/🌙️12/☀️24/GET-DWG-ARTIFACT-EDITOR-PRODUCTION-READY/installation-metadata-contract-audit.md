# Installation metadata contract

The package schema at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📦️packaging/🧬️schema/🏷️manifest/🔣️.json` requires a nonempty ordered dependencies array. Every item has exactly `pluginId` and `version`, a nonempty plugin ID, and a version matching `^=[0-9]+\.[0-9]+\.[0-9]+$`. The first dependency must identify the declared `extends` host. Existing tests require errors matching `dependency` for empty or non-exact pins and `declared host first` for the wrong first ID. Preserve order because descriptor and package dependency arrays are compared deeply.

The installation caller invokes `installedExtensionMetadata(generationDirectory, record)` when constructing each watch snapshot, spreading its result after the roster record. Its existing integration test requires `{tags: ["tools", "viewers"], dependencies: fixtureManifest.dependencies}`, derived from the exact installed descriptor. Installation persists `🔣️.json`, `🛂️.descriptor.semio`, and the component receipt with each generation; package admission binds the descriptor pair and receipt to the manifest. The watch snapshot has to preserve that evidence rather than trust unverified metadata.

The highest-value existing integration test is `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/🧪️tests/🧪️authored-extension-installation-identity/🟦️.ts` (pin checks lines 100–112; metadata stream lines 245–270), with Vitest config `../🎚️config/🟦️.ts`. Route it through `repo test-file` using that test path.

## Installed generation and snapshot schema

The replica-supplied metadata module imported successfully but failed on the existing installed-generation fixture in `20261227T114312744Z-71508-mdj1sp`. Both the producer and the kernel consumer inspect `tags` and `dependencies` constraints that the shared snapshot schema lacked. g1-m08 and g1-m16 had identical copies of the incomplete schema and the same new producer module.

The snapshot schema now declares both required metadata fields. Tags use the existing descriptor tag grammar. Dependencies have bounded identifiers and exact pins using the extension package manifest grammar. The snapshot permits empty dependency arrays, consistent with the kernel's existing snapshot decoder. The installed package verifier still requires its declared host and exact dependency pins.

The focused test installs the existing neutral package into a ticket-owned temporary checkout and exercises the real generation reader. It checks metadata and receipt identity, plus positive and negative snapshot validation through Ajv 2020. All five assertions passed in `20261227T114508573Z-79722-qpq406`.

The same package snapshot was then routed through the real kernel extension source. Its availability event and registry list passed alongside the producer and schema checks, bringing the test to seven assertions in `20261227T115312030Z-13718-tx55xo`.

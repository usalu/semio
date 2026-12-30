# Grouped browser module test against the current trusted-entry contract

The failing import of `decodeTrustedPluginModuleForEntryV1` is the first visible symptom. The only caller of that removed name is the grouped-plugin test. Current hub acquisition, local store inspection and scoped proxy serving call `decodeTrustedPluginModuleBundleV1(bytes, trustedPluginModuleSourceOfEntryV1(entry))` after selecting a strict trusted index entry. Swapping the test import to this pair would still fail the test’s expected-success grouped example.

The [focused witness](grouped-plugin-entry-witness.mjs) checked the unmodified positive fixture with both the current runtime validators and Ajv using the authored deployment and manifest schemas. Run `20261227T143221026Z-14164-rtl9md` confirmed both independently refuse the baseline before digest, controller or request logic runs:

| Input | Required fields absent from the fixture | Fixture fields outside the current input schema |
| --- | --- | --- |
| Trusted index entry | `componentSha256`, `receiptSha256` | `group` |
| Trusted module manifest | `sourceComponentSha256`, `sourceDescriptorByteSha256` | `sourceCutDigest`, `descriptorSha256`, `defaultComponent`, `factories` |

The grouped fixture expects a positive path that binds a source cut and a roster of factory receipts. The current public trusted entry and manifest bind the package of a single source component. The scoped link follow-up leaves the grouped baseline intact. A group-aware publication contract would need an authored producer and a consuming verifier for those group fields before the same positive law can execute. No compatibility decoder, lowered expectation, controller change, full build or sealed edit was made during this follow-up.

## Scope of the Layout release

The held guest is at `/Users/ueli/.l/3f08/c/a048734100d0` and the prepared React host is at `/Users/ueli/.l/3f08/c/8db198a1df0c`. Both have the same deployment schema as the live Original `/Users/ueli/Documents/semio`. The read-only comparison in run `20261227T143312551Z-17965-1iucxn` found SHA-256 `877b7370767c9ca07a2774ba787de313d6d466ba35025a1b89ca952d8a54b773` for all three files.

The Layout Pages route describes the `layout` component with `--profile release --facet browser`, publishes that exact local guest into the Layout playground session, and packages the retained React host with the `layout` site contribution. The candidate browser opens the bundled Layout with the Blank/Demo fixture. This local, single-component path does not download the grouped manifest or validate a Hub grouped publication record. A separately opened Hub document can take the trusted-entry route, outside the local Pages proof.

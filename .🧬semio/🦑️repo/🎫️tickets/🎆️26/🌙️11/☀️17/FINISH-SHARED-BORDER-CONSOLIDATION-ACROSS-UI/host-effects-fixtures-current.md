# Host effects fixture contracts

Updated the existing fixtures and tests to match typed refusal outcomes and actual notification inputs. Recovery now exercises absent, already announced and newer set-aside copies. The ZIP fixture validates its own strings before use; replacement history filters absent JSON entries and compares with Node’s independent deep equality. No production behavior changed.

Verification: the OS TypeScript root checker checked all five affected test sources with zero errors. The combined Bun suite executed 47 tests, 176 assertions, with zero failures. This is a scoped root check, not a full OS dependency-closure check.

Changed files:

- [🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.test.ts)
- [📥️document-load-effects/🔔️replaced-notice/🧪️tests/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🔔️replaced-notice/🧪️tests/🟦️.ts)
- [📥️document-load-effects/🛬️import-outcome/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🛬️import-outcome/🟦️.test.ts)
- [🛟️document-recovery/🧪️tests/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🛟️document-recovery/🧪️tests/🟦️.ts)
- [🛟️document-recovery/🧪️tests/🔣️.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🛟️document-recovery/🧪️tests/🔣️.json)
- [📤️export-effects/🗜️retained-zip/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🟦️.test.ts)

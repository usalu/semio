# Cargo Planning Expanded Projection

The observed Note model invocation carried 533 arguments after 258 issued profile selector pairs. The TypeScript compiler planning projection incorrectly applied the 512 declared-argument limit to this expanded invocation. The projection now reads the existing Cargo profile protocol: 1,536 invocation arguments, 4,096 UTF-8 bytes per argument, and 1,048,576 serialized bytes. Declared inputs remain bounded at 512 before profile expansion. The projection preserves the original selectors and authority.

The actual TypeScript planning port had already run effective configuration and metadata with the expanded invocation. Unit planning passes the same arguments through ordinary owned capture, which does not use the 256-argument interactive conversation gate; unit planning adds its own bounded flags. A focused fake-port regression observes the full 533-argument invocation at the unit-graph call. Neutral JSON cases and Ajv independently validate 533 and 1,536 argument cases; tests also reject 1,537 arguments, oversized UTF-8 arguments, excess serialized bytes, NUL, and invalid types. The test failed on the observed count before the change, then passed with 9 tests and 73 assertions using the light repo Bun wrapper. No compiler or model build was launched.

A separate Rust native graph capture implementation still has a 512-argument, UTF-16-counted guard. Its separate embedded policy and native build adoption make it an independent remaining concern; it is not the TypeScript planning port used in the observed Note attempt and was left untouched while that retry runs. The existing profile consumption tests contain 512-based expectations for their small authored sample corpus; these assertions do not establish an expanded maximum and should be aligned with the canonical protocol when that test owner is next edited. Windows command-line portability for larger hypothetical selector collections is discussed separately in cargo-profile-selector-bound.md.

Touched files:

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/📥️capture/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/📥️capture/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/📥️capture/🧪️tests/🔣️.json`

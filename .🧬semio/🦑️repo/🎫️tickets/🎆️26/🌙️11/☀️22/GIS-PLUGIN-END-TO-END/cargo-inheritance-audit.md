# Cargo Workspace Inheritance Audit

Scanned 5566 manifests and 295 authored workspace tables. Explicit means a workspace root package or a member pattern match; candidate means nearest-ancestor inference and requires membership verification. Explicit package.workspace selects its declared owner. Exclusions are skipped. This is a static scan, not Cargo metadata.

- **explicit** owner `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998`; member `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/📇️catalogue/🧮️evaluators/📦️packages/🦀️rust/Cargo.toml`; dependencies: `semio-s-artifact-norm-en1998-schema-formulas-catalogue-evaluators-pipe`
- **explicit** owner `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998`; member `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/📇️catalogue/🧮️evaluators/📦️packages/🦀️rust/Cargo.toml`; dependencies: `semio-s-artifact-norm-en1998-schema-formulas-catalogue-evaluators-tank`
- **explicit** owner `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster`; member `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/📦️packages/🦀️rust/Cargo.toml`; dependencies: `semio-os-host-media-raster`

No parse errors.

## Verification 2026-12-17T00:24:22.154Z

Scanned 5566 manifests and 295 authored workspace tables.

No missing inherited declarations found.

No parse errors.

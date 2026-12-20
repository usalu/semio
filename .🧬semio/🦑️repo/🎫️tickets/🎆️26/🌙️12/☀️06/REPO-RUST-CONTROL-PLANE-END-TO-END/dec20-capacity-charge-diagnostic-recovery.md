# Restore Native Capacity-Charge Diagnostics

The signed macOS frontend from exact cut `cced550615ed` returned exit 2 and `native-unavailable` for `repo capacity status --charges --json` in both argument orders. The same frontend served the capacity summary and the pressure history. The history flag requests JSON directly.

The native evaluator used `Protocol.const.maximumChargeRows` to decide how many rows to show. The authored and compact runtime schemas both omitted the field. This caused the evaluator to return no response even with an empty ledger, before it could return active counts or aggregate commitments. The compact schema now derives the authored 32-row display cap using its existing generator. The independently bounded full roster contract and the aggregate calculations retain their existing semantics.

The SQLite and Ajv fixture exercised the missing-value regression first and failed with expected 32, received undefined. After regenerating the compact schema, the same test passed all 12 assertions. It checks full authored and embedded Protocol parity against the neutral 32-row projection fixture, along with roster selection and payload validation. The existing Rust evaluator fixtures cover an empty ledger and a 40-reservation projection. The new schema still needs a Rust build and a public-bin probe before the installed release can claim this view.

[Physical roster oracle](</Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧪️tests/physical-charges.test.ts>) · [Neutral projection](</Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️charge-report/🔣️.json>)

The selected native Rust decision regression now also passed in managed run `20261220T132432597Z-88863-wl29do`, exit 0. Cargo selected only `semio-framework-capacity-decision` and the governor admitted one of three requested jobs. That regression checks stable prefix, consistent totals and unchanged admission decisions for 40 physical grants before and after the detail projection. Public installed smoke remains tied to the older release.

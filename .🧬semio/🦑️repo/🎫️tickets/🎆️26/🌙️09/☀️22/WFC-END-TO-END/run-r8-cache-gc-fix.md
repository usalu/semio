# Cache GC Tool Verification Repair

The schema now marks `cargo/home/.semio-ready` as an optional pin. It remains in the protected pin list; only required pins are checked for presence. The verifier and repair now receive the same authored tool selection and exclusions through the shared readiness helper. Failed verification emits the captured tool report, preserving the failing tool names; successful reports stay quiet.

Changed files, under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/`:

- `🛡️tool-pins/🧬️schema/🔣️.json`
- `🛡️tool-pins/🟦️.ts`
- `⌨️command/🟦️.ts`
- `🧪️tests/🛡️tool-pins/🟦️.ts`

Direct registered light Bun test run `20261220T043701454Z-82679-b78m2a` reproduced the new regressions before the fix: 11 passed, 2 failed. Run `20261220T044259667Z-94863-udsce1` passed all 14 tests and 78 assertions after the fix. Tests cover a missing optional receipt, a present receipt, preserved protection, identical verification/repair selections and failed-report forwarding. No actual cache GC or provisioning was run.

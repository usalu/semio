# Native mounted evidence extraction

The protected native runner now imports its exact compiler request and captured-evidence parser from `🌎️hub/🧪️tests/🔄️catalog-live/🧊️native/evidence.ts`. The ticket gate and focused test import the same leaf. The parser and request were moved without changing their assertions or wire fields; the leaf's Cargo request type import is type-only. The runner continues to perform credential issuance, process ownership and scoped capture around that parser.

The focused test still invokes the canonical `readCargoExecutableTestRequestV1` validator. It loaded successfully, so no validator replacement or admission bypass was needed. `repo tools exec --light bun -- test ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/COMPOSABLE-STDIO-PLUGINS-AND-LIVE-PLUGIN-MANAGEMENT/native-mounted-group-gate.test.ts` passed four tests and 43 assertions in run `20261229T134646178Z-32752-kflrpu`. These are portable evidence checks, not a mounted native execution.

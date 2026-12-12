# Bounded Cargo Stage Output

Compile and lock generation retain bounded raw and filtered diagnostic tails, while streaming complete output and preserving the inner run log. Oversized human-readable lines are fragmented with an explicit notice outside the diagnostic tail. Metadata remains complete; explicit machine-readable Cargo messages retain complete streamed lines. Separate decoders preserve UTF-8 per stream. Other operations retain their existing full output contract. Cancellation remains owned by the original process control.

Focused regression run `20261211T002343073Z-71108-drbcwk`: 12 passed, 62 assertions, including a real harmless child and cancellation, multi-megabyte diagnostics, split UTF-8, metadata interleaving, full machine messages, lock diagnostics, and SQLite as an independent ordering oracle. Red test before implementation: `20261211T001533750Z-63398-4im1v2`. Tests ran locally on macOS; no full Cargo build, native Windows or Linux runtime test, promotion, or parity artifact change was performed.

## Source hashes

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧬️schema/🔣️.json`: `83c12aed5e8482211f8682bb5fc46f8a21578b40eadaeca5fdd7711804d65286`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts`: `c099afd330a3e0d4b7f1b619215000c80a4004d6350331d5b654d6da898b1174`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts`: `90c8dff46ac3375e186cf819c5d988b853c382e10f7305a1802b2fb734f3a20e`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🧪️tests/🟦️.ts`: `5e79c01f3f4a83296b31d37ceefaf6b023b6ca7cb258e691695f89dd7970a050`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🧪️tests/retention.test.ts`: `8db02fabee494ecd52bfe35134217409739da231e6670896388892199857cd0a`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🧪️tests/retention.json`: `c428f962af72b9faacefc1c3d6adae50491f5b544d764e4897011a6ca5108bb9`

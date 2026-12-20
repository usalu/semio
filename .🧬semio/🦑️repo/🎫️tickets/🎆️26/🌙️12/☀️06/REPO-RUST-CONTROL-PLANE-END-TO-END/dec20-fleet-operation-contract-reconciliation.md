# Fleet operation contract reconciliation

The two failures found while auditing retained Rust needed different repairs.

## Ordinary Cargo build

The authored [operation catalogue](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json:2045) declares a 2,048 MiB default for `cargo build`. The current and archived catalogue agree, so the former 1,536 MiB fixture assertion was stale. The fixture now checks the authored budget. No capacity policy changed.

The [worker completion handler](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts:148) already serializes published WASM artifacts. The [requester](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts:250) validates that result before fetching and validating the blobs against their reported sizes and digests. The shared [remote operation schema](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json:162) had lost the artifact row, result property, transfer limits and bilingual artifact fault still referenced by both sides. Those fields are restored from the preceding archived schema at `cb12bded8d0`, including 64 files and 536,870,912 aggregate bytes. The wire bounds count and field shape. The existing transfer owner still validates the aggregate bytes, relative paths, duplicate names, and blob size and digest.

The neutral artifact vectors check the boundary at 64 and 65 files, aggregate bytes immediately above the authored cap, and invalid path forms. Ajv independently verifies the same closed result wire; the existing Python oracle verifies the selected WASM list. The [build fixture](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/build.test.ts) exercises successful worker result validation and typed artifact failure paths, with an in-memory content store.

## Process Matrix

The current authored catalogue and its archival counterpart both omit `dev process-matrix`. The [standalone registration schema](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🔣️.json) describes the staged command. It is not a production catalogue row. The [typed worker handler](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts:84) additionally requires the exact retained source, current signed readiness, worker signing identity and portable verified checkout. Those checks are exercised by injected fixtures.

The [checkout-worker registration owner](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts:166) now consults the same table used by worker authorization before starting Process Matrix readiness refresh. A local advisory receipt cannot advertise an operation that catalogue authorization will refuse. Default-route tests verify refusal before any readiness or capacity port runs. Injected tests retain the signed expiry, retained checkout and terminal evidence checks. No registration was added.

All 21 scoped tests passed with 203 assertions. Scoped whitespace verification passed. No Cargo, live worker action, or install ran.

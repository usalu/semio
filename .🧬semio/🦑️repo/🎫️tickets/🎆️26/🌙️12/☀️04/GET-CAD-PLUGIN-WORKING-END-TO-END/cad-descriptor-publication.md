# CAD descriptor emitter publication

Fresh playground run `20261209T120433896Z-95285-rrw1v6` compiled and staged the macOS descriptor emitter `semio-plugin-describe`. Its subsequent immutable descriptor bundle pin failed before opening a file in the privately copied stage under `ep/darwin`. The pin owns the emitter binary, receipt, index and thousands of retained compilation blobs. The normal playground exited 1. The source copy and the compiled artifact were separate files. The error named neither the captured relative file nor the differing identity fields, so it cannot establish a compiler race or an APFS close-time change.

The capture now reports the bounded relative filename and changed device, inode, mode, size, modification time, change time or link count. It retains all previous file, descriptor, ancestry, content and ownership checks. A targeted regression changed a copied file from one to two bytes. It failed against the earlier generic error and passed after the change. The full capture suite passed 25 tests and 210 assertions, including independent SQLite and AJV checks, in `20261209T125449928Z-84270-fjgo44`.

The genuine 15,653,176-byte arm64 binary remained unchanged across three private write, sync, signature-read and descriptor-close sequences. One hundred small manifest open/write/close sequences also kept the measured identity stable. Four standalone immutable publications passed. An owned publication under original-resource authority passed using the exact binary and independently verified digest `30aba4ed7a23acc9b8ef96d0936895042d1594573912170cca120c2f2af189a9` in `20261209T125523798Z-85208-7btymj`. These probes used the same host and volume and a ticket-owned destination. The failing real invocation had different admission and output custody, and the original cause remains open.

A single new ordinary playground run `20261209T125457850Z-84518-omsyw0` is active. It retrieves current source under its normal owner, independently records further capture refusals, and retains the strict current-host/extension acceptance gate.

## Files

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/📥️sources/📦️capture/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/📥️sources/🧪️tests/🟦️.ts`

The full-bundle probe now republishes every member declared by the real producer into a ticket-owned destination under original-resource authority. Its executable-only predecessor exercised one file and could not reproduce a defect that depends on the retained bundle. The complete probe published 4,024 files in 24.605 seconds and exited 0 in `20261209T125825046Z-90656-web1bm`. Recomputing the production path from the published binary, receipt and index digests gave the exact failed destination fingerprint `0b6bb1df3e76d3d50c4292bbdf0cd588b733c398f13423ada683b423d5a87834`. The probe used a private ticket destination and did not publish a production generation.

The normal playground retry accepted that descriptor emitter as fresh and published the exact production pin at 13:09:37.598 UTC. A read-only check confirmed its manifest contains all 4,024 files. The retry continued into the 1,049-unit CAD component source plan. The earlier capture refusal did not recur. [Probe input](descriptor-publication-probe.ts)

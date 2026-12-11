# WGPU Picked File Custody Trace

The page creates one file table per shell. hold allocates a token and currently evicts the oldest entry when the 64-file bound is exceeded. An admitted token may therefore disappear during a multi-range worker import.

## Ownership paths

- Drop: browser-host installs its listener before constructing the transport and initially uses a no-op notification. The listener holds a file before notifying. Transport silently ignores closed/faulted state and post failures. Worker receive can ignore messages when closed, closing, failed or quarantined, and optional bindings can discard a pre-boot notification. There is no acceptance acknowledgement or rejection release.
- The WASM lifecycle queues received tokens. With no current document session the drain clears the queue without release. start_browser_open pops before validating action session and current editor, so either validation error also loses the token. Busy opens alone put it back.
- Pick: host-io picks, holds, and sends metadata. Routing releases on ordinary refusal, cancellation, and unsettled sniff; successful routing hands ownership to import or owner-resolution refusal branches, which release. Import releases after its inner operation, including cancellation and errors.
- Routing range read failure previously propagated without release. The narrow fix awaits the existing release helper before returning the original read error. The helper ignores release failure. Successful routing remains owned by the caller.
- Shell retirement removes listeners and closes transport, but the table has no explicit dispose and in-flight pick or drop can still hold after teardown. Collection depends on pending closures and operations releasing references.

## Verification and remaining work

The neutral custody fixture records the failed-read and successful-route outcomes, but no executable harness currently connects it to the real WASM route. Production WASM execution, including a failed read and failed cleanup, remains unverified because compilers and browsers are unavailable under the active capacity constraint. Fixture structure was validated with managed lightweight Node. No full test or compiler was run.

Changing eviction to capacity refusal alone converts routine lost tokens into capacity exhaustion. Safe admission requires coordinated handling of pre-boot delivery, rejected or failed posting, worker acknowledgement or release, queue discard and early errors, refusal presentation, and retirement/in-flight operations. Tests must exercise the real WASM route and transport lifecycle, with actual File range bytes checked against an independent built-in/library oracle.

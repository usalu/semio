# Flow Compiler Growth Custody

In `w3v2SfH`, the Flow Wasm wrapper inherited phase marks `off` from the nested reserved stage. The Cargo launcher passed that environment to the admission broker and grant-growth port. The port attempted a parent rebuild booking, but the phase-mark guard returned no booking immediately and the broker described that result with its configured 15-minute timeout.

Compiler growth now requests the explicit compiler-growth purpose. The gate checks the carried plan against the live parent ledger, matching ID and positive reservation, before it can request rebuild custody despite suppressed phase marks. Ordinary phase-mark requests remain suppressed; funded parent rebuild and the supplemental fair-queue grant remain necessary. The strict Wasm physical-room check and the 6144 MiB cold-final estimate are unchanged.

The existing unit-growth suite passed 11 tests and 51 assertions via the registered light Bun tool. It covers suppressed marks, live parent authentication, concurrent supplemental grants and cancellation cleanup. The initial focused test failed before the fix. Immediate failures are logged with a parent-custody diagnostic; the existing generic broker timeout message remains unchanged.

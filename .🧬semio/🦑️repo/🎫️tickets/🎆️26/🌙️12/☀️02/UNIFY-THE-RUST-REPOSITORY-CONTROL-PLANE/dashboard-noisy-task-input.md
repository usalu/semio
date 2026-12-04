# Dashboard Keyboard Input During Heavy Task Output

The terminal applied all the connection's available frames before it handled keyboard events. The transport batch allowed 256 frames, while each output frame could contain up to 64 KiB. A task or restored output pane could therefore make a single terminal input turn parse up to 16 MiB. Headless consumers use the transport batch for their reads.

The terminal now handles collected keyboard input before applying another receive batch and uses the schema-owned interactive budget of 16 frames and 32 KiB of output per pass. It admits the first frame whole even if it is larger than the normal byte budget, so a valid large frame can always make progress. When the following frame would exceed the budget, the connection keeps it for the next turn and wakes the view. Control messages and terminal bytes retain their FIFO order. The wire schema defines maximum frame size, and the daemon owns subscriptions, output history, and task termination.

The language-neutral fixture includes full-size first frames, a byte boundary across interleaved controls, and a frame-only boundary. Both the application projection and an independent Node Buffer implementation consume the same cases. Ajv validated the sourced journey vectors. The independent suite passed 52 assertions.

The isolated standalone macOS test uses the real task launcher, workspace daemon, PTY and independent vt100 screen model in English and German. A fixture process waits until the test view is ready, then continuously writes large colored terminal blocks. The keyboard opens Tasks and sends Stop to the same process. The fixture writes a separate cancellation receipt and yields between backpressured output blocks so its own signal callback can run. This separates application latency from the artificial producer's event-loop starvation. The old optimized executable's first fair-producer sample took 84.9 ms to navigate and 94.9 ms to stop in English, and 82.6 ms and 83.3 ms in German.

[Neutral oracle](🗑️generated/noisy/oracle.log) · [Baseline private PTY](🗑️generated/dashboard-noisy-before-r6.log)

## Paired Results

The baseline optimized executable was SHA-256 `babf3acd4b9052416239e41d4a8e3ec9ab02ece62ca0287e1d303a43e09bb7f9`. The updated optimized executable built under a normal host reservation and froze at SHA-256 `d11c6aba55e8b4bdbe017b5ad53751a0c2cf67e159204f4b065269864e3e5424`. All six runs completed both language workflows and observed the original process's exit 130 and separate cancellation receipt.

| Measured action | English before | English after | German before | German after |
| --- | ---: | ---: | ---: | ---: |
| Navigate to Tasks | 80.4 ms | 83.1 ms | 89.1 ms | 85.1 ms |
| Stop the same task | 89.6 ms | 93.6 ms | 87.7 ms | 95.2 ms |

The updated navigation samples ranged from 76.7–87.6 ms. Cancellation ranged from 85.8–95.4 ms. This workload shows comparable response times across builds. The neutral wire regression establishes the new maximum work per terminal turn independently of load and took both Rust wire tests through the current optimized build. The Windows source-envelope check passed for the terminal and wire crates. [Paired receipt](🗑️generated/noisy/paired.json) · [Rust wire tests](🗑️generated/dashboard-noisy-wire.log) · [Windows source envelope](🗑️generated/noisy/windows-envelope.json)

## Complete Journey Coverage

The optimized executable passed all 53 maintained standalone macOS cases across two invocations. The sweep passed 52 cases in 166.71 seconds, including the new noisy task journey and the fleet, task stop, replay, and launcher workflows. One native Test File fixture lacked the required owning Repo path. With the verified native Repo executable explicitly provided, that case passed on the same dashboard binary in 5.44 seconds. The verification used the standalone PTY harness throughout. [Journey sweep](🗑️generated/noisy/full-pty.log) · [Native Test File retry](🗑️generated/noisy/preview-retry.log)

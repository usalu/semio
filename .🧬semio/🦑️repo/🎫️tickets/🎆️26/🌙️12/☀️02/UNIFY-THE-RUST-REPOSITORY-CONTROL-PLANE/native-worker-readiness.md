# Native Worker Readiness

## Worker collection

The existing fleet status reader starts a private read task on its owning Rust repository executable. The native task uses the dashboard fleet store’s physical-origin enumeration and bounded record reader, with the published readiness policy for silence, refreshing workers, heartbeat files and server exclusion. It publishes each origin’s observed readiness as soon as it is available. The optional timing ledgers run after the readiness scan and enrich the same rows. The collector keeps its last publication when the source times out or is cancelled.

The task bounds directory enumeration, worker count, file size and concurrent reads. The worker process can exit at the authored five-second deadline even while its output pipe is full. Missing, torn and unreadable status files preserve the origin’s absent classification. A scan that hits its bound retains the observations it made and marks the source incomplete. The private dispatch and launcher-bound executable can carry another fleet reader.

## Live measurements

With workers, fleet, rates and memory reading the live store together, the TypeScript oracle first published its 16 workers at 3.817 seconds. In the native run the first worker was available at 1.241 seconds and all 16 at 1.661 seconds. The broader four-source reader still completed around five seconds as other readers reached their deadlines. The public origin worker query took 5.503 seconds through the new executable and 5.442 seconds through the earlier installed executable. Both returned the Windows worker’s tools stage, the same recorded attempt count and the same 12-hour timing totals. A second public query in German returned the worker in 9.358 seconds with an intentionally invalid inherited reader path, verifying the launcher supplies its owning executable. The other fleet readers can still push total query time beyond five seconds. [Reader instrumentation](verify-worker-observations.mjs)

## Verification

The shared physical fixture preserved eight worker rows and excluded the group server and invalid origin name. The independent TypeScript implementation produced the same complete rows, refusal payloads and recent timing results. Ajv validated the native process messages against the authored fleet schema. Cancellation stopped publication after the first row. The deliberately backpressured native pipe exited with 124, and a store with more than 512 workers retained its bounded partial result.

Five focused readiness tests and 44 fleet and heartbeat regression tests passed. The dashboard fleet store passed 19 tests with one explicitly ignored live-store check. Live-store measurements were made on macOS arm64. The subsequent rates verification ran the native worker task against the same physical fixture inside a real Linux ARM64 kernel. Native Windows execution remains unverified. [Linux worker and rates verification](native-fleet-rates.md)

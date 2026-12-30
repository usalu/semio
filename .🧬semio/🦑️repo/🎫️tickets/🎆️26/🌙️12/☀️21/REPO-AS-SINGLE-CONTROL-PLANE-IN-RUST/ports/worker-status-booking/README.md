# 🎟️ The Mac worker status service books itself

a. `serve --client` runs with `SEMIO_HOST_CAPACITY=off` (it must start at once), so the warden claimed it as `unadmitted-run`. That counts as *working*: the override for a request waiting 2 min never fired while it lived.
b. Once it listens, the service holds its own `interactive-service` grant (256 MB, `🧬️service.json#/$defs/admission/const/booking`) with `tryHoldHostCapacityV1` and declares it serving, so it is charged what it holds (after 60 s: max(128, 1.25 × resident)).
c. It never queues: a host without room is asked again every 30 s and the service runs meanwhile. A second instance books nothing; the booking ends with the service. `SEMIO_HOST_CAPACITY=off` stays.

The trigger is in `🟨️status.mjs` (`book` option), so the implementation digest changes and the next `install` swaps the running service. The running process is untouched.
Only the script's main passes the real booking, so tests that run the script write no live ledger.

## State

**Nothing run** (waiting for TESTS OK). New tests: `👷️worker-status/🧪️booking.test.ts` (4). Also to run after applying: `🧪️bounds.test.ts`, `🧪️status.test.ts`, `🧪️lifecycle.test.ts`, `🧪️life.test.ts`.

## Apply

    sh apply.sh --apply

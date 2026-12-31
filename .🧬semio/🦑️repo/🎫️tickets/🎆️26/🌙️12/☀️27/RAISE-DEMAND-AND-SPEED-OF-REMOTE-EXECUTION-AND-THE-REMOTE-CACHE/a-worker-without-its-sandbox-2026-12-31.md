# A worker without its sandbox takes no units, 31 December 2026

Stage `a-worker-without-its-sandbox-takes-no-units-stage`, sum `5cd3822775d8fbf7448651f226c237185b8938888f8aa44ae878960795bf1648 17 a-worker-without-its-sandbox-takes-no-units-stage`.
After `room-is-judged-at-the-units-size-stage` only. No base text is changed by room, so every base is live.

Nothing was run: no test, type check or light run. Done only: single-file syntax checks, JSON parsing, the Python model against its case file.

## The fault, read in live

`selectRemoteExecutionSandboxV1("auto")` returned `isolated-root` (confinement `none`) whenever the host's own probe failed or took over 10 s. The worker chose once, at start.

A sandbox lost while the worker runs, as live does it: `sandbox-exec` fails closed, so nothing runs unconfined. But the unit ends as `completed` with `exit_code` 71 (bwrap: 1; a missing launcher: 127). The requester sees a compile failure, and the worker keeps taking units.

## Changed

- `auto` on macOS or Linux is the own sandbox or nothing. An explicit name and Windows behave as before.
- The worker waits before it registers: pauses 2, 4, 8 … up to 180 s, probe limit 10 s, as a process that does not block. It reports `absent` with code `sandbox-unavailable` and its own sentences (refused, slow, lost; en and de), without headroom. It reports `absent`, not `refusing`, because the scheduler overwrites the reason of an unregistered machine that says `refusing` with "not registered". No new code, so installed readers accept the row.
- A launcher that fails for a unit makes a `refused` result (`not-ready`). The worker then reports `refusing`, polls no more and probes until the sandbox answers.
- Readiness no longer probes in `auto` (it restarted the role every 15 s). The sidecar counts a waiting worker as joined, so a successor hand-over does not wait for registration.

## Other callers of the selection

- `worker` (only run-time choice), `agent readiness` (above); `serve --local-workers` and `workers` go through the worker.
- Tests that relied on the fallback now name a sandbox (`CLUSTER_SANDBOX_V1`): the cluster harness, the fleet restart test, the Bazel test, three offload cluster tests; the worker's codegen test.

## Tests

Run: `L/🔒️sandbox/🧪️tests/🩺️probe/🟦️.ts` (new, with `🔣️.json` and `🐍️.py`), then `L/🔒️sandbox/🧪️tests/🟦️.ts`, `L/👷️worker/🧪️tests/🟦️.ts`, `L/🧪️tests/{🟦️.ts,🔎️why,💽️disk,🌐️fleet,🌐️fleet/🔁️restart,🔧️bazel}`, `L/⌨️command/🧪️tests`, `L/🛰️sidecar/🧪️tests`, the three offload cluster tests.

**Red on live:** "auto never falls back to the private root…", assertion `toThrow(/not available/)` ("its sandbox does not answer here"). Also red: "a unit whose sandbox does not start is refused…" (`refused, not-ready, null`; live says `completed`), "a worker registers only after its probe confines…" (`why it takes no work`), and every test that calls a new function. Green guards: the private root for its name and Windows, the model agreement.

## Doubts

- **Checkout tests and remote operations never go through this sandbox** (read: `execute(checkoutRun.argv)` in the worker). This stage does not change that. A waiting worker takes none of them, but a confining one still runs them outside the sandbox.
- **Linux without a usable `bwrap` stops lending.** I found no `bubblewrap` in `.devcontainer`. Containers without user namespaces now wait for ever instead of running in the private root. That is what was asked; someone should count the Linux workers first.
- A loaded mac whose probe takes over 10 s stays out until a probe answers in time.
- A unit that itself prints a first line starting `sandbox-exec: ` or `bwrap: ` and fails is refused and runs elsewhere or at home.
- `one-reading-operation-passes-a-drain-mark-stage` also changes `👷️worker/🟦️.ts` (three separate lines). It must be rebased after this one.
- One test uses a real 0.2 s time limit on a child process.

# 🛰️ Land gates on workers, one file at a time (2026-12-26, blocker g1-server-1404)

Stage: `~/.local/share/semio/land-remote-gates-stage` (`after: land-hold-stage`, which is after `common-batch-4-stage`). Nothing landed. No `repo land`, gate, typecheck or cargo run.

## Cause, from the land logs (`🗑️generated/landings/common-batch-{3b,3c,4}-land.log`)

- One refused file aborted its siblings and sent the whole gate here (all three logs).
- `the fleet handed the file back to the queue 2 times without running it` (3c, 4): an unqueued file is dropped after `maximumRequeues: 1`; landing never queued.
- 3c also: two infrastructure refusals opened the fleet circuit; the typecheck ran here as `cancelled`.

## Design

`🚉️land/🛰️remote` treats every test file (and the typecheck) on its own. Policy `gates.remote` in `🚉️land/🔣️.json` and its schema.

| Answer for one file | What happens |
|---|---|
| verdict, pass or fail | stands; a failing test is never asked again |
| `retryReasons` (infrastructure, worker-policy, remote fault, unreadable answer, expired or not verified on the worker, …) | asked again, avoiding the workers known to have failed it (`semio-avoid`), until `attempts: 3` |
| no room (`capacityReasons`) | queued at the scheduler for at most `waitSeconds: 120` (was 60, and only with a prediction) |
| no room, prediction beyond the bound | here at once (this is the only "the hub is faster" rule) |
| any other reason | here |

- After one file waited the whole bound in vain, later files do not wait until a worker answers again.
- Files left over are `open` in a new outcome kind `partial`. A consumer that only knows `verdict` falls back to running everything here, so nothing can be passed unseen.
- The gate runs only the open files here, after the fleet pass, and merges both. A local red that names no test stays a red beside remote reds.
- A file that failed remotely is not offered to the fleet again while it waits here; a file that only found no room still is. A whole gate is marked refused only for a non-capacity reason.
- The fleet circuit inside the port counts files (after their retries), not single answers.
- `📒️baseline` measures open files here; it now also passes on expired rows of a remote measurement (before, such a file could count as passed).
- Offload client: a queued run is one unpinned action (before: after a queue timeout it queued again on each peer, up to 4 more full waits). This also changes the Rust gate, which queues.
- Log, English and German: per file `ran on <worker>`, `did not verify it … asking another worker`, `waiting for an idle fleet worker`, `runs here after the fleet pass: <why>`; per gate `N verified on the fleet, M to run here`.

## Strictness of a remote verdict (unchanged by this stage)

| Point | Guarantee in the existing code |
|---|---|
| Stage bytes | entries travel by SHA-256 (`after`), the bytes are input blobs; the worker refuses unless its replica holds every `base` (`awaitCheckoutRevisionV1`); the overlay is built by the same `landBuildOverlayV1` |
| Live cut | the request carries the requester's replica cut; the worker runs only if its replica covers it. It may be newer, as the tree here also moves during a local run |
| Tool | the worker serves only with a sealed implementation proven equal to its live tree (`certify`), same OS and architecture; a missing pinned test tool is not a verdict |
| **Not guaranteed** | the installed versions in the worker's `node_modules` and its Bun version are not part of the request; only readiness and the lock hold cover them (`worker-dependencies-lock-drift.md`) |

Added strictness: expired or not-verified rows and a non-zero exit without a named test can no longer pass a remote file.

## suite-law and Rust gate

- **suite-law: nothing to build.** It already goes through the same port (four law files, none needs a git checkout). It ran here because of the refusals above.
- **Rust: already runs on workers** (queued groups, hedged here after 300 s executing). In batch 4 the group ran on g1-m07 in 331 s; the rest of the 468 s is, by the log, the hub-side memory admission: `rust: waits for the running gates: … 22528 MB needed`. The other gates send their fleet request before that admission; Rust sends it only inside the gate. Missing: admit memory around the local run only (`landSideBySideV1` would wrap `rustGateV1`'s `local` port instead of the whole gate). Not built.

## Typecheck: what splitting needs (not built)

Today one compiler program (checked scripts plus importers), declared 8448 MB.

1. A planner that computes the importers once and partitions the checked files by owning `tsconfig` or import component; a declaration and its script stay together; ambient and augmenting declarations go into every shard.
2. Each shard run with explicit paths and no importer expansion (the command has `noImporters`), with its own declared need; the class value 8448 and the peak learned per first file both do not fit shards.
3. Merge and deduplicate diagnostics and drift rows before the baseline split.
4. A law that the shards together report exactly what one whole program reports.

Measure first: the measured peaks are 4291–7167 MB, and if most of that is the shared closure, shards will not shrink enough. A worker with more free memory may be cheaper.

## Cost to know

On a full fleet a gate can now spend up to 120 s waiting before it runs here. A typecheck that never fits any worker waits that long whenever the scheduler gives no prediction.

## "Another worker"

Guaranteed when the failing worker is known (remote fault, unreadable answer, expired, not verified, pinned refusal). A refusal or lost operation of an unpinned action names none; the retry is then a new action that the scheduler places, possibly on the same machine.

## Overlaps

| Stage | Files | Note |
|---|---|---|
| `land-hold-stage` (base) | `🚉️land/{🔬️gates,📒️baseline/🟦️.ts,🔣️.json,🧬️schema,📖️texts}` | my versions build on its tree |
| `common-batch-4-stage` | `🚉️land/{🔣️.json,🧬️schema,📖️texts}` | carried by land-hold; land in order batch 4, hold, this |
| `implementation-digest-2-stage` (pending) | `checkout-test/{🔌️client,📐️policy}` | 2 + 1 textual conflicts; the call becomes `checkoutTestPlatformV1(host,origin,pin,klass,need,queued,implementation,[...avoided])`; whichever lands second rebases |
| `land-verdicts-stage` (record only) | `🛰️remote`, `🔬️gates` | do not land |

## Files

Under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`:

- New: `🚉️land/🧪️tests/🧩️per-file/{🟦️.ts,🔣️.json,🐍️.py}`, `🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🧭️another-worker/🟦️.ts`
- Changed: `🚉️land/{🛰️remote/🟦️.ts,🔬️gates/🟦️.ts,🔣️.json,🧬️schema/🔣️.json,📖️texts/🔣️.json,📒️baseline/🟦️.ts}`, `🌐️remote-execution/🚀️offload/🔬️checkout-test/{🔌️client,📐️policy}/🟦️.ts`
- Changed tests: `🚉️land/🧪️tests/{🟦️.ts,🛑️fleet-circuit,🔮️predicted-wait,📌️pass-cut}`, `🚉️land/📒️baseline/🧪️tests/🟦️.ts`, `🌐️remote-execution/🚀️offload/🧪️tests/🧷️memo-root/🟦️.ts`

Three old laws stated the replaced behaviour (abort siblings; no prediction means no wait; blind bound at most 60 s) and were rewritten.

## Tests

Scratch copy of the import closure, `~/.bun/bin/bun test`, one file at a time, each under 15 s and 230 MB (hub load 50–75).

| Test (below `🏗️build/`) | Result | Exit |
|---|---|---|
| new `per-file` on the base sources | 0 pass, 6 fail | 1 |
| new `another-worker` on the base sources | 0 pass, 2 fail | 1 |
| `per-file` | 6 pass | 0 |
| `another-worker`, `queued-gate` | 2 + 2 pass | 0 |
| `bounced-placement` / `target-platform` | 3 pass / pass | 0 |
| `fleet-circuit`, `predicted-wait`, `pass-cut` | 7 + 2 + 2 pass | 0 |
| `grant-wait`, `fail-fast`, `side-by-side`, `gate-queue`, `first-wait-line` | 3 + 2 + 6 + 5 + 1 pass | 0 |
| `suite-law`, `baseline/retry` | 6 + 7 pass | 0 |
| `🚉️land/🧪️tests/🟦️.ts`, name filters (remote, gates, policy, texts) | all selected pass | 0 |
| `checkout-test/🧪️tests/🟦️.ts`, filtered | 16 pass, 48 not run | 0 |
| `📒️baseline/🧪️tests/🟦️.ts`, filtered | 3 pass, 14 not run | 0 |
| `memo-root` | 2 pass, 2 fail (same two on base: scratch has no git marker) | 1 |
| `baseline/flaky` (land-hold's) | 3 pass, 1 fail (scratch has no Python interpreter) | 1 |

Still to run, on a free machine: the three filtered files in full; `memo-root`, `baseline/flaky`; `baseline/{load-timeout,unverified,reuse}`, `✋️hold`; remote-operation, scheduler, Rust-gate and fleet-run tests; typecheck; `repo land check`.

## Not verified

- Types: no typecheck ran.
- Everything against a real fleet: queued gate files, `semio-avoid` for gate actions, the queue timeout, the 120 s bound.
- Whether the four law files pass in a worker's overlay.
- `waitSeconds`, `attempts` and `retryReasons` are chosen, not measured.

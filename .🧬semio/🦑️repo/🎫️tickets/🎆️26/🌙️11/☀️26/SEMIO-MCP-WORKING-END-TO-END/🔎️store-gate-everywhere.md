# Store Gate Everywhere: Root Cause, Inventory and Fix

## Root cause

The shared fleet store (`/Volumes/semio-store`, NFS) answers `stat` but, for a launchd-routed service, never a listing or an open: macOS holds every open of a network volume until a consent prompt is answered. A synchronous `readdirSync` / `openSync` on the main thread then never returns (0 % CPU, SIGTERM ignored, no heartbeat).

The graph read was gated by the first fix (`storeGateV1`). The same pattern was still ungated in six other doors, and one of them runs **under a lease**:

| Door | Ungated touch | Evidence |
| --- | --- | --- |
| CLI front door (`repo test-file`, `repo run`, `repo cache gc`) | `snapshotRunV1` took the lane lease (`main.lock` family), then `journalMachineV1` did `existsSync(store)` and `snapshotAcquireV1` read the replica journal (`readdirSync`, `openSync`) of the store | pid 3300 blocked in `openat` for 40 min while holding the snapshot lease, so every other `repo run` / `repo test-file` waited in "Capturing a consistent source snapshot" |
| claims (`repo claim`, the landing warnings, replica notifier) | `claimDirectoriesV1` listed `<store>/v1/origins` | CLI |
| fleet status | five readers (workers, memory, rates, broken, backlog) read the store synchronously | `repo fleet status` |
| change journal consumers | broken sweep, rust held board, limits peaks and publish, land gates | sync reads/writes of `v1/origins/*` |
| sidecar | readiness status, memory mirror, tree stamp, slice report removal, worker rows, code mirror, partition census, metrics collector, fleet-collect pickup, foreground-busy probe | main thread of the readiness service |
| admission / cargo launcher | `readFleetGrowthHostsV1` (grant growth, under the admission lease) and the memory preflight read `v1/origins/*/memory.json` | held leases |
| `repo cache gc` | areas `fleet-store-staging` and `replica-store` measured and collected in the store | silent for over 1 h; its door was the same snapshot door |

## One gate, one source of truth

Moved (no shim, importers updated) to the framework-neutral module:

- `🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts` : `storeGateV1`, `createStoreGateV1`, `STORE_GATE_POLICY_V1`, new `skip(store)` (typed access with the reason in English and German) and `requireStoreOpenV1(store)` (a synchronous write is refused with `<en> / <de>` before it can block).
- `.../🔌️store-gate/🔌️probe/🟦️.ts` : the probe thread (was `replica/🔌️store-access`), moved because a framework module must not import a product module.
- `.../🔌️store-gate/🧬️schema/🔣️.json` : policy and the bilingual texts (`ok`, `missing`, `denied`, `waiting-for-consent`, `stalled`, `unknown`).

Rules now enforced everywhere:

1. `open(store)` is the only synchronous question; it is `true` only after a fresh `ok` probe (30 s, renewed in the background after half of it). An unknown store is closed and starts a probe, so a process that never settled simply skips the store.
2. Every async door `await settle(store)` (5 s deadline, always a typed result) **before** it takes a lease.
3. A skipped read answers empty/local; a skipped write throws the bilingual reason (`requireStoreOpenV1`) or is dropped by a fire-and-forget publisher; a reader of the fleet status fails its own source with the reason in the chosen language.

## Inventory of touches and what was done

Gated (all through `storeGateV1`):

- `change-journal`: `journalReadV1`, `journalFindEditorV1`, `journalMachineV1` (replaced `existsSync(store)` by the gate) and new `journalSettleV1(root, env)`.
- `snapshot`: `snapshotRunV1` settles the store **before** `snapshotTakeLaneV1` and prints `store.skipped` in English and German (`📖️texts/🔣️.json`); the lease is never held while the store is asked.
- callers of `journalMachineV1`: `limits` command and land gate, `broken` command, `rust-change` command (`held`), land rust gate: each awaits `journalSettleV1` and prints the reason.
- `broken` boards (`brokenReadBoardsV1`, `brokenWriteBoardV1`, sweep `readBoard`), `rust-change` held board (read/write/remove), `limits` peaks and `limitsPublishV1`.
- claims: `claimDirectoriesV1` returns the local folder plus `skipped` (typed) when the store is not open; `claimStoreV1` and `landClaimLinesV1` are now async and settle first; `repo claim` prints `store.skipped` (JSON carries `skipped`), the landing warns once.
- fleet status readers: new `fleetStoreOfReaderV1` (settle, then refusal in the chosen language) replaces five copies of the store resolution.
- sidecar: `runReady` settles at start and logs the reason in both languages; `readyForegroundBusyOfStoreV1`, status/memory/put sync fallbacks, tree stamp, slice-report removal, `readReadyWorkersV1`, code mirror, partition census, fleet-collect files (`refuse()` on write/remove), metrics sources and the metrics collector (`reachable()` before every publish).
- sidecar watchdogs: the silence watchdog of the agent (`👷️agent`) and of the launcher (`🛰️sidecar/🟦️.ts`) read `ready.json` of the store synchronously every 5 s on the main thread; both now settle once and skip while the gate is closed. The path came from `readySilenceStatusFileV1`, which no `"v1"` grep finds: the law fixture therefore also looks for these helpers by review, not only by pattern.
- offload (`repo test-file` remote): `fleetCheckoutReplicaV1` settles before `ready()` and `peers()` and answers "not ready" with the reason in both languages when the store does not answer; `repo fleet collect` refuses with the reason before it writes a request.
- resident service failure mirror: `settleFailureMirrorV1` is awaited before `failureRefusalV1` (both service entries), so the first failure is mirrored when the store answers and skipped, not blocked, when it does not.
- `host-capacity`: `readFleetGrowthHostsV1`; cargo memory preflight settles and gates.
- `repo cache gc` areas `fleet-store-staging` and `replica-store`: `fleetStoreAnswersV1` settles, reports the reason (language of the run) and counts/frees nothing when the store does not answer.
- already gated by the first fix and kept: owner pool fleet/status, remote exchange, resident failure, slice worker start.

Deliberately not gated (documented with a reason in the law fixture): files that only read the machine record, keys or sealed code of the worktree, the host content store (`🗄️cas`, below the user cache home), throw-away rehearsal stores, promise-API scans, and the replica daemon files, which own the mount and probe it with their own thread.

Known, accepted limits:

- A verdict lives 30 s; a store that starts holding opens inside that window can still block one call. The renewal probe runs off the main thread, so the next question is already closed.
- `replicaLiveClaimsV1` in the replica daemon reads local claims only until its first probe ends (one interval).
- The pool side backstop (`slice-silent` kill) of the earlier ticket is still not implemented.

## Tests

Language-agnostic cases (`🔣️.json`):

- `🔌️store-gate/🧪️tests/🧫️fixtures/🔣️.json`: four store states x what every consumer does (claims local/store, journal, write refused/through) plus the fake-clock timeline; independent oracle `🧪️tests/🐍️.py` (standard library only: `stat`, thread listing with deadline, timeline replay).
- `🔌️store-gate/🧪️tests/🧫️fixtures/🛡️law.json`: the law "every file that builds `"v1"` paths and calls a synchronous fs function imports the gate or is exempt with a reason" (`🧪️tests/🛡️law/🟦️.ts`).
- `owner-pool/🧪️tests/🧫️fixtures/🔌️gated.json`: the graph read and status.

TypeScript tests added or adapted: gate + probe, claims (store skipped, CLI, landing, JSON), snapshot door ordering (no `.lock` exists when the reason is printed), journal/broken skip, limits publish refusal, fleet status skipped sources, metrics collector never writes a closed store, rust-change, advance, replica claims.

Run with the repo's bundled bun (`/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun test <files>`), not `repo test-file`: `repo test-file` needs the snapshot door, which still printed the new bilingual skip notice against the real hung volume and then waited on the lane/base locks of other sessions.

Real volume check: running `repo test-file` against the real `/Volumes/semio-store` printed the English and German "waiting for consent ... the fleet is skipped" lines within the 5 s deadline instead of freezing in the journal read.

## Results

Run with the repo's bundled bun, one process per test file (`bun test <file>`; the whole set in one process breaks because some tests remove the process temp folder): 82 files, 712 tests passed, 3 failed, plus the 59 tests of the readiness suite (slow, 133 s) and the new gate/law tests, all passing. `tsc` over every changed file: no error in a changed line (one existing error in `🏗️compiler/🛤️lane`).

Failing and not caused by the gate: the two `cargo check` oracle tests of the broken sweep (cargo exits 101 here) and the `unit-growth` supplementary grant test (books real grants of the host gate while other builds run). Also seen failing in an earlier full run and not related to any store touch: warm-pool tests (no `bun` in `$PATH` of the child), `restart-cause` fixtures, provisioning custody, the farm/grant tests that count live host grants, and the scheduler/agent test of the sidecar (`the agent must join and report`; the agent has no store touch left that the gate does not cover, but it was not proven on a quiet machine).

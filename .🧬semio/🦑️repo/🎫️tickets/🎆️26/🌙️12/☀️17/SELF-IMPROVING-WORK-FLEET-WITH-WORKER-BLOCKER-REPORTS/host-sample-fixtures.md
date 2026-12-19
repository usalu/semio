# Host sample fixtures: `attachedImages`

Schema `Host` (`host-capacity/🧬️schema/🔣️.json`) requires `attachedImages` (integer >= 0 or null). About 240 test fixtures and vectors (TS, Rust `json!`, Python oracles, JSON) built host samples without it and failed `host sample shape` / `Closed host capacity Host required`.

## Change

- `host-sample-fixtures.py` (kept here) adds `attachedImages: null` (unknown) to every host-sample literal that has `swapOutMegabytesPerSecond` and `openFilesMaximum` but no `attachedImages`. It only touches test and fixture files, matches braces per object, and is idempotent.
- Applied over `🧰️framework` (host-capacity, agent-sessions adapters, repo and os product tests). Skipped: `🔁️replica` and the `-orig06` backup.
- Rust `unit_ceiling::history::tests::neutral_compiler_history` (crate `semio-framework-capacity-run-request`, `🏔️ceiling/history.rs`): a complete row of the older shape (no `peakChargedBytes`/`pressured`) made the ledger `Invalid`. It is now dropped as a miss, the Rust twin of `olderObservationShapeV1` (`OLDER_OBSERVATION` validator derived from the schema).

## Results

- Rust green: run-request (22), run-admission, sampling, lanes, estimates, ledger (49), growth-client, decision `--lib`.
- TS host-capacity: 54 failures down to 34; no `attachedImages` shape errors remain.
- Remaining reds are not shape problems: warden pace/swap/handover tests, `🪟️lane-scale`, `🌱️growth-light-lane` (scenario missing in native-cases.json), `🪶️small-request`, `💸️spare-arithmetic`, Python-oracle equivalence of upgrade/quiet vectors; Rust `semio-framework-host-capacity-tests` (unit-peak `7772.0` vs `7772`, warden-held reason, sqlite reference `never` vs `memory`, blockers oracle); `semio-framework-capacity-decision` test `ladder` does not compile (`heavy_waiter` takes 3 arguments, test passes 4).

## Round 2: the remaining reds of host capacity, code against test drift

Rule used: a test follows the current schema and the law of 2026-12-18 (a request is never refused for its size; `never` only for a declared hard floor `minimumMegabytes` above the host limit, the idle override may dip at most half the floor below it, pressure from others admits at what the host could give); where code lagged the schema or a committed oracle, the code was fixed.

### Code fixed (it lagged the law, the schema or its own oracle)

| Area | Root cause | Fix |
| --- | --- | --- |
| `never` in the decision | TS refused on the whole size of any request, Rust only on a declared `minimumMegabytes`; the Rust limit ignored the interactive reserve | TS `decideHostCapacityV1` and `hostRequestNeverFitsV1` refuse only with a declared minimum; Rust queue measures `infeasible` against the budget limit beside the interactive reserve (`Budget.reserve`), the slot limit is unchanged |
| unit-peak `7772.0` vs `7772` | `admission_host` and `with_unmanaged` built `f64` JSON numbers | both emit the canonical integer number through the existing `integral_numbers` |
| `memorySwapHardV1` | hard swap line held for any stale swap although schema and oracle say "only while live or ours" (`memorySwapHardOwnedShareBasisPoints`, floor division) | code and oracle read the live or owned rule |
| warden pace | `urgentPaceMaximumMilliseconds` missing in schema and code; tests and oracle had it | schema (EN, DE), `paceHostWardenV1(urgent)`, loop passes critical pressure with swap-out at `memoryChurnMegabytesPerSecond` |
| warden sources | code digest named `🪓️termination/🚦️guard` one level too high and omitted `📡️sample`, `🤝️handover` and the native memory port | paths and inventory corrected |
| warden handover | two incompatible designs (pipe `--ready-fd` and offer over IPC); the loop only had the pipe, tests and module the offer | one design: `spawnHostWardenSuccessorV1` returns an offer over private IPC (`createWardenOfferV1`), the loop releases only an exact live receipt after cleanup, retries without release when the child died; entry sends `warden-ready-v1` over IPC; `createWardenHandoverReporterV1` reports each failure once |
| collector memory | `wardenCollectorMemoryDangerV1` and `sampleEvidence` missing | added, wired from the real sampler evidence to the disk controller |
| aborted retry, ensure lock, idle orphan | owner announced a retry after abort; ensure ignored a live lock; orphan release ignored birth, children, service and stopped state | fixed; `wardenLockHolderV1` added |
| `backingBasisPoints` | read by TS and Rust, absent from the schema | added to `Policy.memory.pressureCharge` (EN, DE) |
| possible memory | compressor share that the sample withholds under pressure was not counted | `hostPossibleMegabytesV1` counts it |
| ancestor override | decision read `availableMegabytes`, gate and tests pass `headroomMegabytes` | decision reads the headroom |
| pressure checkpoint | the schedule oracle and fixture of the shared SQLite schedule were missing | `🐍️schedule.py` and `🔣️schedule.json` added |

### Oracles and tests moved to the law

- Sqlite reference model: `never` needs a declared minimum; the idle override uses `available`, drained room plus half the floor. Stored expectations of `🧫️fixtures/🔣️.json` regenerated by `regenerate-neutral-expect.ts` (kept here); the two named `never` cases now declare their hard floor. The Rust reference test pins the cargo gate for the ramp groups like TS.
- Upgrade and followup oracles had `null` written into Python by the earlier fixture script (now `None`; the script writes `None` for `.py`), the upgrade oracle follows the idle override; stored vectors and the blockers vectors were regenerated.
- Warden marks oracle emits `driver`; memory safety fixture gained the five cases its tests name; host policy literals (3000/1000 ms) follow the schema.
- Starvation, unachievable-head, hold-and-wait (a never-reachable request is reshaped to `possible` after the unreachable time and admitted, the oracle and simulator do the same; only the growth of a running grant is refused), aged-reservation (a head the host cannot reach reserves nothing), background-class, idle-grant reclaim, leaked images (attaches is a reason again), shipped policy, wait notice, the gate refusal test and the `growth-light-lane` scenario (added to `native-cases.json`) follow the same law.
- Rust: `unit-peak` strips `lightLane` like the TS test; the decision `ladder` test compiles (4 arguments).

### Still red, owned by other work in the tree

`lane-loan`, `lane-scale` (also a stray `zz.test.ts` probe), `spare-arithmetic`, `small-request` (light lane scaling), `funded-plan` and `scaling` (`mandatoryPlan`, `fundedHostPlanV1`), `service-held` (`hostServiceBlockedV1`), ladder gate and `foreign-row` fingerprint (class `tooling` in the Grant definition), `grant-record` (stats sidecar), `cargo-grant` (cargo wrapper), `zz-parent-grant.test.ts` (a probe through `repo cargo`). Rust: decision `lane-loan` and `lane-scale`.

# Gate backfill and cheap waiting (2026-12-10)

## Finding 1: EASY backfill already exists; what froze the queue

The decision (`📏️decision/🎫️queue/🦀️.rs`, mirrored in `📏️decision/🟦️.ts`) already implements EASY backfill, enabled by the shipped
policy (`wait.backfillMarginBasisPoints 5000`, `backfillAllowanceMilliseconds 600000`, `backfillAssumedMilliseconds 300000`,
`backfillFreezeMilliseconds 900000`, far head yield `farHeadBasisPoints 7500` / `farHeadMilliseconds 300000`):

- shadow = first stretched end of running grants that carry `expectedMilliseconds` after which the head fits (`backfill_shadow`);
- a later request runs ahead when it ends before the shadow (head not aged) or fits beside the head at the shadow (`backfill_cap`);
- without a shadow it runs ahead by allowance until the head waited the freeze (`backfill_allowed`).

Live data of this host (`repo capacity status --json`, 2026-12-10 07:45): head `graph-plan` 5747 MB, minimum 2135, floor 2048, waiting 2391 s;
three cargo requests 763 MB fixed + 1088 MB per job (least need 1851 MB, expected 663791 ms); grants: the resident `interactive-service`
(320 MB reserved, 1110 MB observed), two quiet runs, one lent run; headroom 1525 MB, reachable 3096 MB, unmanaged 8526 MB.

Why nothing ran ahead:

1. Nobody fits at the moment: headroom 1525 MB is below the head's floor (2048) and below the least need of every cargo request (1851).
   So at this instant the stall is a memory stall, not an ordering stall: the unmanaged 8.5 GB (finding 2) leaves the budget too small.
2. Whenever memory did fit a smaller request, the head (aged 40 min, far from fitting) was frozen: no running grant has an estimate
   that makes the head fit (the holders are quiet runs without estimate and the resident service), so there is no shadow; the allowance
   froze after 900 s; the far-head share (`reachable - head - grants admitted since the head arrived`) was already eaten by the
   running grants. The head was `line` because `reachable` (3096 MB) counted the resident service as releasable, although a service
   never ends by design. A head that can only start after a service ended is not schedulable: it must not hold anything.

## Change 1 (implemented): persistent holders are not reachable

- Schema `🧬️schema/🔣️.json`: `wait.persistentOperations` (array of operation names; en/de description).
- Shipped policy `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`: `persistentOperations: ["interactive-service"]`.
- Rust `📏️decision/🎫️queue/🦀️.rs` (`memory_budget`) and TS `📏️decision/🟦️.ts` (`decideHostCapacityV1`): the reachable memory
  (`reachableMegabytes`, the drain of the line, the barrier and the relaxed floor) is `min(available + observed of the non-persistent
  grants - floor, budget - committed of the persistent grants)`. A head whose least need exceeds it holds no line and no barrier;
  a `floorMegabytes` head (graph plan) takes its reduced floor sooner (`relaxed`), an ordinary one gets the existing unreachable notice.
- Tests (new): `🧪️tests/🗿️persistent-holder/` (fixture `🧫️fixtures/🔣️.json`, independent Python oracle `🐍️.py`, TS test `🟦️.ts`,
  Rust test `🦀️.rs`, registered as test target `persistent-holder` of `semio-framework-capacity-decision`). Vectors: a 6000 MB head
  with a 2000 MB service among the holders freezes the stream to nothing under the classic count and lets all three 700 MB requests
  run under the persistent count; a reachable but not far head keeps the strict line under both; a head that fits runs.
- Verified: TS `persistent-holder` 2 pass (+1 skipped native cross-check when `SEMIO_NATIVE_CAPACITY_EVALUATOR` is set); the existing
  `allowance-backfill` (7), `head-of-line` (11), `starvation` (9), `hold-and-wait` (17), `head-yield` (4) suites still pass.
  `📏️decision/🧪️tests/🟦️.ts` has one failing session-cap test (`a session over its budget uses memory ...`) that does not involve a
  persistent operation (its policy is unchanged by this change); that file carries other sessions' uncommitted edits.

### Not changed (documented)

Estimating releases for grants without `expectedMilliseconds` from `backfillAssumedMilliseconds` would give every head a shadow, but
it changes the pinned vectors of `allowance-backfill` (their oracle assumes "no estimate, no shadow") and trades safety for speed;
needs its own vectors and a decision on the freeze.

## Finding 2: why a waiting `repo` client costs ~230 MB

Measured (`ps`, 30 bun processes, 3.7 GB in total) for `repo test-rust ...` (pid 6893):

| process | RSS | role |
| --- | --- | --- |
| native `repo test-rust` | 8 MB | native binary, the only small part |
| bun door `🚪️door/📜️script.ts` | 60 MB | startup trampoline |
| bun `...loader.js <digest> --semio-role=door repo test-rust ...` | 220-235 MB (peak 666 MB) | the whole sealed tooling bundle, running the TS command |
| native `repo cargo ...` (the queued part) | 19 MB | the only process that actually waits on the gate |

The TS command (`🦀️test-rust/⌨️command/🟦️.ts`: select targets, fingerprint, schedule) runs to completion before it spawns
`repo cargo ...` and then only awaits that child. The child queues in the native gate, so the 230 MB loader and the 60 MB door idle
for the whole wait; with the head-of-line wait of 40 to 60 minutes this is the dozens of ~300 MB chains that make up the unmanaged
8.5 GB. `repo capacity status` shows these parents as lent/quiet grants (512 MB reserved, count for nobody).

### Design for cheap waiting (not implemented; too large to do safely in a shared tree)

1. Native-first admission: the native `repo` binary (8 MB) already parses the command. For commands whose heavy leaf is known
   without TS planning (`repo cargo`, `repo exec`, `repo run`), it queues the exact request itself before it starts the door and
   loader, and starts bun only after the grant. Waiting then costs 8 MB instead of 300 MB.
2. Handoff instead of await for TS orchestrators (`test-rust`, `test-file`, `run`): the TS part returns a continuation (argv and
   environment of the leaf command, post-processing flags) and exits; the native parent, which is alive anyway, queues and runs the
   leaf and applies the post-processing natively. Removes the idle loader and door entirely during the wait.
3. Interim, safe in-process lever (follow-up): before awaiting a child that reported `waiting for capacity`, call `Bun.gc(true)` and
   drop the large module caches; the warden already SIGSTOPs and compresses idle loaders under pressure (the `suspended 6, resumed 5`
   counters of `repo capacity status`), so the observed 220 MB are the compressed remainder.
4. Admission count: cap parallel waiting TS parents per session (`maximumWaitersPerSession` is 12; lowering it bounds the unmanaged
   waiting memory to 12 x 300 MB per session).

Nothing of finding 2 was implemented: (1) and (2) touch the native entry, the door and the test-rust contract, which other
sessions edit right now, and they need their own tests in both languages.

## Verification status

- Rust: `SEMIO_LANGUAGE=en repo test-rust semio-framework-capacity-decision::persistent-holder` could not run yet: the new policy key
  makes the installed repo binary refuse the checkout ("stale-binary-contract") until the automatic `repo run repo-mcp:install`
  finished. Run it after the install (also `semio-framework-capacity-decision::allowance`, `::starvation`, `::light-lane`).
- The gate crates that embed the schema (`host-capacity/🎫️gate`, `🛤️lanes`) take `persistentOperations` through the same schema
  file; the policy-reading code ignores unknown-to-it keys only through the schema, so a rebuilt binary is required (the install).

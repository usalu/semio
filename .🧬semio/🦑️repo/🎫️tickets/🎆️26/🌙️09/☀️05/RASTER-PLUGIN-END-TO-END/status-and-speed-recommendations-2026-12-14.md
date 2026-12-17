# Raster Plugin End to End: Status, Problems, Forecast and Speed Recommendations (2026-12-14)

## 1. Progress

The raster dev server (`@semio-tech/framework-os-dev:dev-raster-react-prototype`) has not served yet. What blocks it now is graph planning time, not code.

The dev launch has gone further each time:
1. Graph planning: passes.
2. Build storage: passes.
3. Framework Rust build: passes.
4. Raster component source boundary: was refused, now passes.
5. Raster component build: 1081 units, 0 failures, "built, described and materialized".
6. Nx cache upload: failed with `Unauthorized`, now fixed.
7. Dependency install: one network drop (`ConnectionClosed`), retried.
8. Nx restart request (exit 76, stale implementation): retried.

The current attempt re-reads the full project graph after the graph service restart (cold memo). At last check it was 67 minutes in, with 639 of 1074 owners read.

| Area | State |
|---|---|
| Raster TS (2 test files, typecheck of raster sources) | green |
| `semio-framework-job` full suite | 107 passed, 0 failed |
| Pixels crate | passed |
| Native repo binary (capacity clamp, disk admission, image growth) | rebuilt and installed as `e2763c18…`; lanes 29, shards 23, growth 8 and capacity decision tests all pass |
| Raster editor crate | split into 4 crates; boundary passes; new crates and the editor compile |
| Raster workspace native tests | not yet run to completion: disk-full and memory refusals, then paused so the dev launch has the host |
| `authoring_law` helper fix | unconfirmed; no clean run yet |
| tests-16, retained-command, raster layer tests, APNG, PNG import performance | source fixes in place, not yet compiled or run under the new binary |
| raster-js `test`, `test-renderer-contract`, `canonical-architecture` | not run, blocked behind the dev launch |
| wasm32-wasip2 builds, `semio-framework-raster` | not run |

## 2. Forecast

These are estimates on this 16 GB host with no live fleet workers:
- **Graph planning:** about 30–60 more minutes. Then about 15–40 minutes of build and serve, because most crates are cached in the unit store now. The dev server should be up in about 1–1.5 hours if no new defect appears.
- **Browser check:** the end-to-end check in the browser (open, paint, import PNG, refuse APNG, undo, two clients) follows the dev server, about 30 minutes.
- **Rust baseline:** the raster workspace tests need 1–2 hours serial, then `semio-framework-raster` and wasm32-wasip2 another 1–2 hours. They start once the dev server is up.
- **Total:** about 4–6 hours to a fully verified goal, if no new real code defects show up. Each one found so far cost 0.5–1.5 hours, mostly in rebuild time, not in fixing.

## 3. Problems Found and Fixed

Infrastructure that blocked every build on this host:
1. **Stale build-owner registry** (`BUILD_OWNER_MANIFEST_ABSENT`): registry sync, plus automatic reconcile in code.
2. **Graph budget refusal** (1076 projects against a 1000 limit): budget rows added for the raster dev targets.
3. **Warden and slice-pool workers left stopped (`T`), deadlocking the graph:** the warden verifies that processes really resume and has a `stranded` state; the slice pool unparks before it grows.
4. **Unadmittable memory requests** (7267 MB on a 16 GB host): the need is clamped to the ceiling in TS and Rust.
5. **`repo test-rust` picked the seed launcher:** fixed.
6. **Stale native storage journal** (`namespace-created`, "line 4 refused"): guarded readers retire it through the code's own path, and the cleanup also removes orphan charge receipts (`nx.json`), which caused "allocation disagrees with quote".
7. **Concurrent cargo lanes overcommitting the fixed 31 GiB Rust image** (repeated ENOSPC): per-lane disk admission from recorded peaks, rustc, LLVM and linker ENOSPC classified as disk-full, and a growth cap that had made growth impossible (12% host share was below the current size). The idle collector now runs the drain.
8. **Misleading `plan-grant-unfundable`:** "measured 0 MB … above what the host can give". The real reason is now kept, and unmeasured plans keep queueing.
9. **`Unauthorized` after a successful 66-minute component build:** a 401 from the fleet cache was passed through to Nx. A refusal now disables the remote cache for the run, a dropped upload is not an error, and the Nx patch catches remote calls.

Real code defects:
1. Job construction: a declined clock during the return-table birth now becomes `ClockPending`.
2. Job `ClockStride`: a regressed clock reading made `latest_us` go backwards. It is now monotonic and rebases.
3. A stale retirement test expectation (the release-only cold law) was updated.
4. `original-work-grant` was missing `required-features = ["testkit"]`.
5. The raw-allocation oracle was missing a field (E0063).
6. The owner-isolation test import path was wrong.
7. Image-shard schema and fixture drift was fixed.
8. Raster `authoring_law` was ported to the observe-callback API, and the helper now funds the full quoted demand.
9. tests-16 had a missing import and a recursion limit.
10. Two call sites of `settle_framework_reserved_admission` had the wrong arity.
11. The raster editor crate (417 KB) exceeded the 256 KiB source boundary. It was split into `-clipboard`, `-store-preparation` and `-action-bridge`.

APNG refusal, construction re-entry, PNG import performance and two-client tests were implemented earlier. They are still waiting for compile and test verification.

## 4. What I Expect Next

- Graph planning should finish. After that, some build or serve defects will likely appear in the raster React prototype that no one has seen yet, because it never got this far before.
- The editor crate has only about 7% headroom under the boundary. Copy and paste (37 KB) and media export (49 KB) are the next candidates to split out, after making them generic.
- More ENOSPC is likely if two heavy jobs overlap. The new disk admission reduces it, but Nx has no collect-and-retry.
- The raster workspace test run will probably expose a few stale tests, as job and image-shards did.

## 5. Resource Use

I'm not saturating the host by choice. The bottleneck is a single 16 GB machine with 0 live fleet workers and a fixed 31 GiB Rust image:
- **Two heavy jobs:** running the dev launch (graph plan about 4–6 GB) and the raster workspace test (8.4 GB) together caused `plan-grant-unfundable` and ENOSPC every time. Serializing them was faster than repeated failures.
- **Agents:** up to 6 Sonnet agents ran in parallel on independent code fixes (storage journal, disk admission, image growth, job regressions, crate split, Unauthorized). Investigation and code work run in parallel; only the heavy compile or test runs are serialized. Haiku was barely used, because most work needed building and fixing, not read-only audits.
- **Freed resources:**
  - deleted old generated ticket output (about 18 GB);
  - ran `repo cache gc --area=rust` repeatedly;
  - stopped a duplicate raster build;
  - stopped the idle semio MCP server and its 73-minute `generate` build (about 8 GB of reservations);
  - stopped zombie waiter shells.
- **CPU:** mostly underused during graph planning, which is single-process and I/O-bound. That is a structural limit (see 6.1), not something more agents can fix.

## 6. Clean Long-Term Solutions for Development Speed

Ordered by expected impact:

1. **A persistent graph memo that survives service restarts.** A restart turns a few-minute plan into 30–70 minutes, and today restarts are needed to load any build-tool fix. Persist the verified owner memo and inventory per content digest on disk, and hot-reload changed build modules (the `.mjs` and `.ts` of the resident service) instead of restarting.
2. **A plan per target closure, not per repository.** Planning one dev target reads all 1074+ owners. Plan only the closure of the requested target, and keep shared closures warm.
3. **A real fleet, or no fleet.** Each half-up fleet endpoint costs time: single-flight unavailable, a 401 from the cache, waits. Make every remote cache or execution call strictly best effort, with a fast health gate (one probe per run, then local), and never fail on a remote error. This principle is now partly implemented in the Nx front and patch; extend it to every remote path.
4. **One host-wide admission for memory and disk across all tools**: cargo, Nx, graph plan and bun install. The Rust side now has disk admission; Nx, graph and installers should reserve through the same ledger, with priorities, so a dev launch preempts or queues a background test instead of both failing.
5. **An elastic Rust image:** a sparse, growable image or sharded lanes by default, so the size follows demand within host free space. The growth plan is fixed; detach-free growth would remove the busy-image limit.
6. **Source-boundary early warning:** a fast lint, in the `repo` pre-check or the TS typecheck, that reports crates above 85% of the 32-file / 256 KiB boundary. Then a split happens during authoring, not after a 60-minute build. Keep crates small by default, with a crate per domain seam.
7. **Cheap and incremental test targets:** `--workspace` raster tests compile about 1000 crates. Test only the changed crate plus its direct dependents (`repo affected` style). Split heavy dependency fan-in, such as stdio or 3d crates pulled in by raster tests, behind dev-only test features.
8. **No-restart tool changes:** the stale-implementation restart (exit 76) and the native binary rebuild for Rust infrastructure fixes cost hours. Version the tool implementation per run, let running commands finish on the old version, and keep TS and Rust twins of policy in one schema with a generated oracle, so a policy change needs no native rebuild.
9. **Agent ergonomics:**
   - Ticket `🗑️generated/` cleanup must never delete logs of live runs. An agent's cleanup broke a running launch here.
   - Provide `repo` status commands that report "who holds memory and disk now". I had to inspect `ps` to find the 4 GB MCP reservation.
   - Make retry-on-transient a `repo run --retry-transient` flag instead of ad hoc shell loops.
   - Waiting on `pgrep -f` matches its own command line, which caused several stuck waiters. Provide `repo wait <run-id>`.
10. **Fewer heavy concurrent jobs per 16 GB host:** a declared host profile (small, medium, large) so policies such as parallelism, image size and graph memory adapt automatically.

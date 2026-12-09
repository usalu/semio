# 📊 Progress, Blockers and Development-Speed Proposals (updated 2026-12-08 12:30)

## Progress

| Area | State |
|---|---|
| Handcrafted UIs | Written for all 15 norms. Common pieces are now shared building blocks (`handcrafted-workspace` blocks, the new `handcrafted-windows`; see `shared-norm-building-blocks-2026-12-08.md`). **Not compile-verified since that refactor.** |
| Viewer handcrafted tests (8 norms) | Written; not run. EN 1995/1996/1999 fixtures still have `@@` vocabulary placeholders. |
| Compile (`check --tests`) | Green at 02:00 (before the shared-blocks refactor); unknown since |
| Tests (`test --no-fail-fast`) | Norm root only: 48/48 ✅. **The 15 norm workspaces have no test result yet.** |
| EN 1992 law test (55/55), E2E (15 routes × en/de) | not run |
| `repo` native install | ✅ generation 9ec4… is live and includes the narrowed contract check (proposal 1 below is done) |

Honest summary: the 02:52 estimate ("mid-morning") was **missed**. Since about 03:00 the time went to the build pipeline refusing builds, not to norm code. The norm code has been ready and waiting for a working compiler since then.

## Problems since 02:52

| # | Problem | Fix | Status |
|---|---|---|---|
| 10 | `repo` refused to start whenever the capacity schema bytes changed (#7) | Contract check narrowed to an `x-contract` projection, with 16 contract vectors; reinstalled (install 10) | ✅ live. Crate tests still to run. |
| 11 | Pinned generation f85e… deleted, so install failed with ENOENT | Restored the generation from the identical dispatcher | ✅ |
| 12 | `BUILD_OWNER_FAILED` for styling-tokens: the field-absent key did not match | `fieldAbsentV1` now matches `build.observation.field-absent`; vectors added | ✅ |
| 13 | Stale sealed snapshot: the pack-json broker closed, then `LanguageTextError` | `SEMIO_REPO_SEAL=promote` | ✅ |
| 14 | Other agents' refactors that were half-landed (repo-command-schema imports, missing cargo-base crate, `Arc<Value>` `?`, 1.4 MB taxonomy include) | Waited, retried and fixed `&*` | ✅ |
| 15 | "Repository Cargo ingress unavailable: checkout contract or environment not admitted" (03:27 → late morning) | Cleared by reinstall and seal promotion | ✅ |
| 16 | **New, current blocker:** framework crate `semio-plugin-reactor-turn` does not compile. `StepContext::reserve_turn_floor` / `release_turn_reserve` were removed from `🧵️job/⏱️context` at 10:07, but `poll-kernel-turn` still calls them. Every norm build depends on this crate. | Sonnet agent dispatched at 12:30 to migrate or restore the API | 🔄 |

## Current state (12:30)

- **Agents**
  - The shared-blocks agent (Sonnet, 9.5 h) is waiting on its norm-root compile, which is blocked by #16.
  - The reactor-turn fixer (Sonnet) has started.
  - The viewer-tests agent is paused until the build is green.
- **Host:** load 9.8 on 10 cores. Memory is effectively full: about 150 MB free and about 4.7 GB inactive.
- **Build pipeline:** one capacity-gated cargo build runs at a time.

## Estimate

Each step depends on the previous one being green:

| Step | Time |
|---|---|
| #16 fix | about 1 h |
| Shared-blocks compile and fixes, all 16 workspaces | 2–3 h |
| Viewer tests and full `test --no-fail-fast` with fixes | 3–4 h |
| EN 1992 law test and E2E | about 2 h |

That makes end-to-end completion realistic **late evening 2026-12-08 / night to 2026-12-09**. This holds only if no further framework API break lands under the norm builds. Each such break has cost 1–3 h so far.

## Anticipated risks

- More half-landed framework refactors from other machines. This is the dominant risk, as #14 and #16 show.
- Compile errors from the large shared-blocks move: unused imports, signature drift, `#[path]` mounts.
- Viewer fixtures with `@@` vocabulary will fail until they are replaced.
- E2E needs the 5 component builds plus the preview; memory allows that only when no other build runs.

## Resource usage (honest)

- **CPU:** not saturated by norm work. Builds are serialized because one cargo test build reserves 3 GiB and RAM is the binding limit on this 16 GB host.
- **Agents:** 2 Sonnet agents active and 1 paused. A long stretch of the shared-blocks agent's 9.5 h was spent polling a refused build pipeline, not working.
- **Should run in parallel and will be dispatched while #16 is fixed:** build-free work.
  - Replace the `@@` fixture vocabulary.
  - Review the handcrafted UIs against their norm texts.
  - Prepare the E2E route list.

## Clean long-term solutions for development speed

1. **Narrow the binary/checkout contract.** ✅ *Done 2026-12-08 (`x-contract` projection); keep extending it to the policy.*
   - `policy_holds` compares the whole 137 KB capacity schema, plus the policy, byte for byte. Any wording edit therefore invalidates every installed `repo` on 50+ machines.
   - Compare only a declared ledger contract: the `Protocol` constants plus a `contractVersion` that is bumped deliberately. Keep descriptions and texts outside the compared bytes.
2. **Self-healing binary instead of a refusal.**
   - On a contract mismatch, `repo cargo` should rebuild and activate the native generation itself (it already knows the source and the install path), under one fleet-wide lock.
   - It should not print "reinstall repo" and exit 2. Today every agent discovers and repeats this manually.
3. **Prebuilt native generations from the fleet.**
   - The fleet already restores helpers ("restored from the fleet, 1.3 MB").
   - Publish the `repo` generation keyed by source digest, so the 49 other machines download it instead of each compiling for 25 min.
4. **One Cargo workspace for all norm artifacts** (or a shared target dir across them).
   - Today 16 separate workspaces rebuild the same framework crates (the dsl, value and scene stacks) 16 times.
   - A single workspace, or a shared lane keyed by framework-crate fingerprint, would cut the test run from hours to minutes.
5. **Never evict a referenced install generation.**
   - The generation GC should treat `dispatch-native.json` and `current.json` as roots.
   - Deleting a pinned generation made the installer fail with a bare ENOENT. Instead it should fall back to the dispatcher binary, as fix #6 did by hand.
6. **Enforce the source boundary when an edit lands**, not when someone later builds `repo`.
   - A pre-land check (`repo land`) on `rust-source-boundary` would have rejected the 1.4 MB `include_str!` before it blocked others' reinstalls.
7. **Capacity ledger hygiene.**
   - Auto-reclaim `.upgrade` and `.attached` markers whose owner pid is gone. The scheduler already does this for its own lock ("Reclaimed the scheduler lock left by pid …").
8. **Diagnostics by default.**
   - Every refusal should name the differing file and digest, for example which part of the schema differs.
   - Install failures should keep their log in `.cache/f/runs`, as other commands already do.
9. **Gate framework API changes when an edit lands.**
   - #14 and #16 were edits that compiled in their author's crate but broke downstream crates for hours.
   - A `repo land` check should compile the reverse-dependency closure of every changed framework crate, using the shared store so it stays cheap, and reject the edit if it breaks.
10. **Fleet-shared compiled framework artifacts.**
    - Key them by crate fingerprint, so a norm workspace on one machine reuses another machine's dsl, value, scene and reactor builds instead of recompiling them under a 3 GiB grant.
11. **Event-driven build completion for agents.**
    - Agents should subscribe to a run's completion event (`.cache/f/runs/<id>`), not poll in `sleep` loops.
    - Every polling turn burns agent time and context without progress.
12. **Admission refusals that say why.**
    - "checkout contract or environment not admitted" should name the differing contract pointer, environment variable or seal.
    - Each anonymous refusal cost 30–90 min to diagnose.

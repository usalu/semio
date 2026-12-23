# boot-schema-reads fix, 2026-12-22

## Verdict

**Not landed.** A landing freeze holds until 2026-12-23 09:30 ("no landings except install A itself"). No live source file was edited.

The staged live variant `~/.local/share/semio/boot-schema-reads-fix/stage-live` passes every test run against it. It is not yet fit to land, because `repo land check` has not finished on it and its two Rust files are not compiled.

## Open steps after 09:30

1. `repo claim list`
2. `repo land check ~/.local/share/semio/boot-schema-reads-fix/stage-live` (type check, Rust check, suite law, declared tests). This must be green, and it is the compile of the Rust part.
3. `repo land ~/.local/share/semio/boot-schema-reads-fix/stage-live --title "boot-schema reads fix"`. The landing records the rollback id.

## Do not copy `files-ff/` onto live

The audit's "19 files, 15 equal their base, 4 new" holds for the hashes (each live file equals `baseSha256Live`). `files-ff/` was built on `~/.ff`, and five of its files have a different base there (`baseSha256Ff` differs from `baseSha256Live`). `~/.ff` carries work that live does not have (holds record, finding bounds, `undone` decision, module-hold declaration scan). Copying those five files would have carried it onto the fleet unlanded.

| File | In `stage-live` |
| --- | --- |
| `🧵️module-hold/🟦️.ts` | `files/` (round 1, built on live) |
| `🗑️ledger/🟦️.ts` | three-way merge of the `base-ff` to `files-ff` change onto live, no conflict |
| `🧯️delete-breaker/🧬️schema/🔣️.json` | same merge, no conflict |
| `🛡️resilience/🟦️.ts`, `🛡️resilience/🧪️tests/🟦️.ts` | left out: the definitions they bind (`HoldsPolicy`, `FindingBoundPolicy`) do not exist in live |

`🔒️boot-own-schema-reads.json` was regenerated from live code (131 rows; it differs from the `~/.ff` one).

## Staged changeset (17 files: 13 changed, 4 new)

Below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`:

- New: `🛡️resilience/📏️finding-text/{🟦️.ts, 🧪️tests/🟦️.ts, 🧪️tests/🔣️.json}`, `🔁️replica/🧪️tests/🧫️fixtures/🔒️boot-own-schema-reads.json`
- Changed: `🔁️replica/⚓️durable/{🟦️.ts, 🧪️tests/🔌️power-loss.ts}`
- Changed: `🔁️replica/🧯️delete-breaker/{🟦️.ts, 🧬️schema/🔣️.json, 🗑️ledger/🟦️.ts, 🗑️ledger/🧬️schema/🔣️.json}`
- Changed: `🔁️replica/🧳️change-sets/{🟦️.ts, 🚦️gate/🟦️.ts}`
- Changed: `🔁️replica/🧳️engine-sets/🦀️.rs`, `🔁️replica/🛬️engine-follow/🧳️sets/🦀️.rs`
- Changed: `🔁️replica/🧵️module-hold/🟦️.ts`, `🔁️replica/🧪️tests/🔒️boot-schema-reads.test.ts`
- Changed: `🛡️resilience/🧪️tests/🔒️eager-reads/🧰️detector.ts`

At 22:58 all 13 live bases matched and none of the 4 new paths existed. `repo land` writes new and imported files before their importers, so the finding-text order is met by landing the stage in one piece.

Claims: none of the 17 files is claimed. Agent 938be06a holds `🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs`, which is not in the stage.

## The three failures

All three also occur on the unchanged live code, so the package does not cause them, and it fixes them.

| Test | Unchanged live code | Audit's run (round-1 package) | `stage-live` |
| --- | --- | --- | --- |
| `⚓️durable/🧪️tests/🔌️power-loss.ts` | 2 pass, 2 fail (g1-m14) | 2 pass, 2 fail | 4 pass |
| `🧯️delete-breaker/🧪️tests/audit-contract.ts` | 0 pass, 1 fail (g1-m18) | 0 pass, 1 fail | 1 pass |

Causes (from the package README, consistent with the failing assertions): change sets rename without fsync and the test did not observe the synchronous calls; the ledger test schema lacked a row kind and a reason that the parity fixture has.

## All tests

"Before" is the package's `logs/before` (round 1, not re-run here except the two above). "After" is `stage-live` in a scratch copy of live (live closure plus stage), one file at a time on this machine.

| Test (below `🤝️shared-worktree/`) | Before | After |
| --- | --- | --- |
| `🔁️replica/🧪️tests/🔒️boot-schema-reads.test.ts` | 2 pass, 1 fail | 5 pass |
| `⚓️durable/🧪️tests/🟦️.ts` | 8 pass | 8 pass |
| `⚓️durable/🧪️tests/🔌️power-loss.ts` | 2 pass, 2 fail | 4 pass |
| `🧯️delete-breaker/🧪️tests/🟦️.ts` | 9 pass | 9 pass |
| `🧯️delete-breaker/🧪️tests/🗑️ledger.ts` | 3 pass | 3 pass |
| `🧯️delete-breaker/🧪️tests/🔗️replica.ts` | 10 pass | 10 pass |
| `🧯️delete-breaker/🧪️tests/audit-contract.ts` | 0 pass, 1 fail | 1 pass |
| `🧯️delete-breaker/🗑️ledger/🧪️tests/🟦️.ts` | 4 pass | 4 pass |
| `🧵️module-hold/🧪️tests/🟦️.ts` | 10 pass | 10 pass |
| `🧵️module-hold/🧪️tests/🔗️replica.ts` | 4 pass | 4 pass |
| `🛡️resilience/📏️finding-text/🧪️tests/🟦️.ts` | new | 2 pass |

Not run: the `🛡️resilience` suite and whatever else `repo land check` selects for the staged paths.

## Rust part: not compiled

- `repo fleet run --on any cargo check <…/🛬️engine-follow/📦️packages/🦀️rust>`: no ready darwin-arm64 checkout candidate. It fell back to this machine and I stopped it by pid.
- `--on g1-m11`: refused, the worker was promoting a new implementation.
- A fleet `cargo check` reads the live tree, so it would not have covered the staged lines in any case. `repo land check` (or `repo stage cargo ~/.local/share/semio/boot-schema-reads-fix/stage-live -- check -p semio-framework-replica-engine-follow`) does.
- By reading only: the two added lines use names already in scope (`fs::OpenOptions`, `replica.durability_mut().note`, `absolute`).

## Other observations

- The first `repo land check` (started 22:33) was stopped by the coordinator after about 18 minutes waiting for memory. It reported no gate result.
- Open per the package: the Rust writer and reader of `🗑️ledger` lack the count, origin and id checks that the TypeScript side gets here.
- `repo fleet status` at 22:58 shows g1-m15's readiness loop failing on `Export named 'cloneOrCopyFileSyncV1' not found` in `🏗️build/🗄️cas/🗃️store/🔁️sync/🟦️.ts`. That is outside this package and looks like a live code skew worth checking.

Blocker reported: no ready cargo worker on the fleet.

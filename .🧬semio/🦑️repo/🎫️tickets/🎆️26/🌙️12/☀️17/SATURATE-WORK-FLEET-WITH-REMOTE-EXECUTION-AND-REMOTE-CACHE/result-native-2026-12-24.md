# 🧱️ Handover of the native lane (25 December 2026, 04:00)

## ⚠️ Data-safety risk, not fixed: deletes get past the mass-delete safeguard (live code has no fix)

The daemon test `a_mass_delete_pauses_until_the_operator_confirms` fails on unchanged sources: replica a reports `publish-paused`, but files are already deleted on replica b (`assertion failed: b.join("d").join("0.txt").exists()`, `🔁️replica/🏃️daemon/🧪️tests/🦀️.rs:176`). Seen 3 times (in the full daemon run and alone, about 40 s), on a hub at load 60 to 90; never tried on an idle machine.

Reproduce on the hub (a direct `repo cargo` run failed here on a sandbox error, so use a stage):

```bash
repo land checkout ~/.local/share/semio/breaker-repro '🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs'
```

```bash
repo stage cargo ~/.local/share/semio/breaker-repro --configuration=prototype -- test -j 2 --offline -p semio-framework-replica-daemon a_mass_delete
```

**Cause (measured by an agent of this lane):** the engine judges deletes in the slices the daemon passes (256 paths), so a renamed directory leaks deletes; a new test saw 256 leave in one slice. Inferred, not measured: up to 768 of 1005 can leave before the breaker trips. The TypeScript twin already expands a vanished directory that is reported by name.

**A fix exists but is not ready:** `stage-delete-breaker` judges a vanished directory whole (Rust, TypeScript, schema, vectors, tests), on top of the two `stage-stale-base` stages. With it, breaker tests Rust 12 and TypeScript 10 pass and the daemon test passes; engine scenarios 247 pass, 9 fail, and no baseline finished to show those 9 are old (the stale-base runs had 9 failures that also occur on live). Nothing more is being done on it.

**Also red on live** (reported by the landing session at 04:42, not examined by this lane): three engine tests that guard data: a cold receive-only join keeps a stale deleted copy; an inbound change that cannot be merged; an inbound edit of other lines that is merged. Look at them together with the safeguard before a rollout.

## What the lane was to do, and where it stands

- `cargo metadata --locked --offline` (root and `🧰️framework`) and `repo preflight` pass on the hub (exit 0, after `stage-compute-3`). `repo-cli` and `repo-mcp` passed `check` in the stage.
- **Not met: no worker was observed passing stage `native` after a fix of this lane.** `✋️holds/🔣️holds.json` holds `native` with `released: []`, so no worker may run it.
- Worker records at 03:17: ready m02, m03, m07, m11, m13, m15, m16, m21 (and m08, m10, m18 on an older stage); not ready m01, m04, m05, m17, m22 at `native`, m06, m19 at `repo-mcp`, m12, m14, m20 at `dependencies`. Some records are days old.

## Next binary (your decision)

Workers run binaries from 21 December. These only reach them with a new one, in this order:

| # | What it brings to the fleet | Where it is |
|---|---|---|
| 0 | Fix the mass-delete safeguard first (above): recommended before any rollout | not fixed |
| 1 | No more silent overwrite of landed versions by an old file (data loss), and deliberate restores are no longer held back | live in the source |
| 2 | Ends the 3 to 10 minute publish loop on slow workers (m01, m15, m17) | live in the source |
| 3 | A hub that started receive-only finds its seal later by itself | already live in the source |
| 4 | `$.findings[N].de` no longer over its length limit (m01, m22) | already live in the source |
| 5 | A green generation that matches today's 7 contracts (m20 can promote) | needs a new green build, no stage |
| 6 | Swap-rate measurement and waiter revision; test builds of the capacity crates | `stage-capacity-clean`, queued |

**What you have to do:** name a time for the release and release the holds it needs (`native`, `self-reinstall`); someone may have to click a permission window on each Mac. Before that, the rollout work in `handover-rollout-2026-12-24.md` is still open (way back proven on the hub, permission rehearsal, further Rust parts compiled). This page covers only what this lane adds to that binary.

## Engine faults and slow publish

**Stale put with a new base (data loss).** Journals: hub put `0aae3068` over `cda87217` at 20:59:39; m17 put `cda87217` with base `0aae3068` at 21:11:54; the hub restored it at 21:37:45. The first theory (a change applied during a publish slice) cannot happen: a pass holds the replica exclusively. Reproduced route: the drift audit records a restore as applied before writing it; publish before the follow, a restart or a requeue then publishes the old content over the new head. Fixed in the stage. **Open:** m17's drift audit restored nothing, so its own route is unknown; new content on an old file during a pending restore still claims the head as base.

**Guard undoing deliberate restores.** After "resumed (gap)" every older file counted as unwatched, so a restore equal to an earlier fleet version was taken for an echo. Fixed: only files stamped inside the gap count. **Open:** why the hub did not publish the two huffman files between 21:36 and 22:43 is unknown; after two gaps without reconciliation the first window is forgotten.

Tests of both: Rust `scenarios` 246 pass, 9 fail (the same 9 fail on live), 11 ignored; TypeScript 97 of 97 and 5 of 5. Overlaps `~/.local/share/semio/rebaseline-lift-stage`.

**Slow publish turns.** A turn of 120 s or more counted as a resume; a resume makes older files suspect; judging them reads all origins' journals (210 segments, 273 MB); that takes over 120 s again. Measured: m15 21 slow turns and 22 gap resumes (median publish 581 s), m17 15/15, m01 11/11, m16/m20/m22 none. Hub load slows it, does not start it. The 6 to 7 minute `walk` on m01 is not explained. No remedy without a new binary was found (a restart was not tried; journal compaction is a held store reclaim). Not done: keeping the journal index between turns. With the fix, a process frozen mid-turn no longer counts as a gap.

## Stages (`~/.local/share/semio/fleet-native-2026-12-24/`), state 04:00

| Stage | Fixes | Tests | State | Needs next binary |
|---|---|---|---|---|
| `stage-compute-3` | live compile error E0061 (half-landed change) | check passed; cargo-request 15 pass, 1 stale fixture fails | live (rollback `stage-compute-3-20261225T021331-97f256`) | no |
| `stage-stale-base-rust` | data loss, restore guard | above | live since 04:42 (`stage-stale-base-rust-20261225T034239-bfeb40`) | yes |
| `stage-resume-gap` | publish loop | daemon 70 pass, 1 fail (the safeguard above); `retirement.test.ts` 4 of 4 | live since 04:42 (`stage-resume-gap-20261225T034240-990aab`) | yes |
| `stage-capacity-clean` | capacity test builds | ledger and sampling tests pass | queued; no more batches on 25 Dec (weekly usage limit) | for the behaviour, yes |
| `stage-stale-base-ts` | TypeScript twin of the restore guard | 97 of 97, 5 of 5 | queued, TypeScript | no |
| `stage-silent` | silent promotion failures (m14, m15) name a cause | 62 of 62; TypeScript and Python agree on 10 vectors | handed over | no |
| `stage-receive-only` | a hub that publishes nothing alerts in `repo fleet status --section=hosts` | 64 of 64 in a scratch copy; type check 3 errors from a summary test already broken on live | handed over, gate may refuse | no |
| `stage-maxlength` | regression tests only | TypeScript 3 of 3 in a scratch copy; Rust not run | not handed over (5 of 6 files equal live) | no |
| `stage-delete-breaker` | mass-delete safeguard | breaker and daemon test pass; engine 247 pass, 9 fail, no baseline | not handed over; review and baseline first | yes |
| `stage-stale-base`, `stage-compute`, `stage-compute-2`, `stage-baseline-daemon` | superseded or scratch | | do not land | |
| `../fleet-native-2026-12-22/stage` | first capacity repair, reuses reverted m03 code | pass | held for you; replaced by `stage-capacity-clean` | |

## Caveat on the test verdicts

The delete-breaker agent saw `repo stage cargo` link stale builds left by another stage's overlay (reported as a blocker; it purged those fingerprints). Verdicts above from stage runs made while several stages shared that build store could be affected; none was rerun. The landing gates test each batch again.

## Other findings

- `unresolved-module` (m02, m22), `super::readiness::unanswered` (m18), `port.withJournal` (m11, m15): gone in the live source.
- m08: old `catalog.json` and land policy in its replica, a completed rebaseline did not refetch them (sent to recovery). Its land-policy guard "no overlay link that is also a source root" exists only in `~/.local/share/semio/m08-land-policy-2026-12-24/`.
- m14, m15 promotion failures: cause **not known**; `stage-silent` makes the next one name it.
- Hub receive-only 10:03 to 20:56: the seal it needed was written at 10:13, after the daemon had looked. At 21:07 it showed `sync: false` again; not diagnosed.
- m12: the `workspace-namespace` refusal names neither path nor repair; an invalid policy file crash-loops the build agent.
- Recorded profile fixture (`🎚️mode/🦀️profile/🧪️tests/🦀️rust/🧫️fixtures`) misses 17 packages since the constraints change of 24 Dec 10:11.
- Hub `repo doctor`: `graph.image-missing` (partition `rust`) at 24 Dec 19:31; `repo tools setup all` not run.
- `repo stage lock` walks hub backups under `.🧬semio` and was killed after 40 minutes (blocker g1-server-1377).
- The contract hold and watcher run again (`missing-half/`); the seven contract files were unchanged.

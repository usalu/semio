# Full walks of the daemon: tree and rows (read in `S/tree`, 23 Dec; nothing changed)

Paths below `🤝️shared-worktree/🔁️replica/`; line numbers drift. Sizes: about 1.29 M rows (516 k live, 773 k delete), about 416 k files on disk outside `.git`, `.cache`, `node_modules`, `target`. No walk was timed here.

## Walks of the tree (filesystem)
| # | Cause | Where | How often | Keep when the watcher is live and the canary confirmed |
|---|---|---|---|---|
| W1 | Start: `clock.walk = 0`, `undiscovered` | `🏃️daemon/🦀️.rs` ~255, ~529 | once per start | yes: nothing was watched before |
| W2 | Timer `walkSeconds` 60, stretched to 9 × its own cost (`walkDutyPercent` 10) | `🏃️daemon/🦀️.rs` ~563; schema `🏃️daemon/🧬️schema` | about every minute, or as long as the duty allows | **rarely (below)** |
| W3 | `seen.full`: `Overflow` (FSEvents `MUST_SCAN`, user or kernel drop, root changed; queue over 65,536), `.gitignore` changed, more than `watchBurst` 5000 paths in a turn | `📡️tiers` `watch` ~79–99; `🏃️daemon/🦀️.rs` ~487 | on the event | yes: events were lost or the rules changed |
| W4 | Resume after not working, or a turn gap over 120 s | `🏃️daemon/🦀️.rs` ~424–428 | on the event | yes |
| W5 | Watcher reopened (`take_resubscribed`) | `🏃️daemon/🦀️.rs` ~483 | on the event | **today it asks for no walk** (only `mark_resumed`); the 60 s timer hides that. It must set `clock.walk = 0` |
| W6 | Rebaseline active | ~526 | at most every 60 s while it lasts | yes, short-lived |
| W7 | Retired origin: `walk_turn` | ~440–466 | every `walkSeconds` | same rule as W2 |
| W8 | Content compare after a receive-only restart | `🔄️engine-refresh/🔬️compare` `sweep_step` ~84 | once per restart | yes |
| W9 | `publish_all` (command, `exit_after_walk`) | `📮️publish` ~37 | on request | yes |
| W10 | Polling fallback | `👁️watcher/🔄️poll` | every `watchPollMilliseconds` 2 s | it **is** the event source there; never "live and confirmed" for this rule |

A walk is scan + `publication_order` (`⚙️engine/🔏️rules` ~26: clones every live path, sorts, dedups) + `publish_paths` over all of them in chunks of 2000.

## Sweeps and row walks (they run beside the walk)
| # | What | Where | How often | Cost in rows | Proposal |
|---|---|---|---|---|---|
| S1 | Directory sweep: `lstat` of every known directory | `📡️tiers` `sweep` | 2 s, duty 10 % | every directory any row names (seeded from all rows) | 60 s when live |
| S2 | Known-file sweep: `begin_scan` clones every path, `lstat`s each, delete rows too | `📡️tiers` `files`, `begin_scan` | 60 s, duty 5 % | 1.29 M clones and `lstat`s | same period as W2; it finds what W2 finds except new files |
| S3 | Recent files | `📡️tiers` `recent` | 30 s live, 1.5 s proving | filters all rows, lists at most 12 directories | keep; already adaptive |
| S4 | Drift audit | `🔄️engine-refresh/🔭️drift` | a cycle per hour | 512 rows a slice | keep |
| R1 | `ManifestDigest::of` + `missing_shared_rows` | `🏃️daemon/🩺️report` ~30–47, `🛡️fleet` `tick` | on changed inputs, then at most every 60 s | all `files` + all `manifest` | incremental: update terms where a row changes |
| R2 | `manifest_rows`, `heads_summary` | `⚙️engine/🧾️proof` ~50–75 | on a new fold; summary at most every 30 s | all `manifest` | incremental buckets |
| R3 | `register_lag` | `⚙️engine` ~388 | 60 s; 2 s while publishing is refused | `manifest` + `files` + judgement | keep counters |
| R4 | State save: `snapshot()` clones every row | `⚙️engine/💽️persist`, `💽️engine-persist` | when dirty, at most every 60 s | all rows | write the log, checkpoint rarely |
| R5 | `requeue` | `⚙️engine` ~766 | open, publish after lag, seed | `files` + `manifest` | keep |

`ManifestDigest` and the heads summary are already gated on changed inputs in this tree (`inputs_of`); in a busy fleet the inputs always change.

## Smallest rule for a far rarer safety walk
`next = (source Live and verification_source holds) and (no Overflow, full, resubscribe, resume, watcher failure or retry backlog since the last complete walk began) ? walkLiveSeconds (3600) : walkSeconds (60)`; every event of W3 to W5 sets `clock.walk = 0`; a canary turning `Dead` or `Unproven` sets the next walk to `min(next, now + 60 s)`. S2 takes the same period. One new pacing value, one function next to `walk_yield`, shared cases for both languages.

**Why nothing is lost.** A walk only discovers local changes to publish (and checks trust). A change the watcher missed without saying so stays on disk and is published by the next walk: up to an hour late, not lost. An inbound put or delete over such a file passes the base-content guard (`🛬️engine-follow`, `keep_lost`), which keeps the local bytes. What gets worse: that delay, and two machines editing the same missed file meet later.

**Not proven.** (1) That FSEvents, inotify and Windows report every loss as `Overflow` (FSEvents mapping read; the other two not). (2) Trust: a complete walk verifies `Part::Walk` (`fleet.walked`); how old that verification may get was not read. A command reading those files was refused by a permission rule and not retried. Check before lengthening the walk. (3) No measurement of what share of the daemon's load W2 and S2 are.

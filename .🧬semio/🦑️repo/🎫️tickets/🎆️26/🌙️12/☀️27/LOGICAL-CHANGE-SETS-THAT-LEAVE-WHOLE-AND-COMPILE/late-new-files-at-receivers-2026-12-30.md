# Late files at receivers that also publish (30 December 2026)

Read only: no restart, no build, nothing changed on any machine. The mesh calls (`read`, `status`, `log`) left their usual run logs under `.cache/f/runs` on the hub.

## Short answer
The premise does not hold: **edits are as late as new files.** The affected machines are simply far behind with everything received. Likely reason: the follower works through a fixed apply plan in small slices, once per turn, and turns last minutes because of publishing.

## Which source this is
- The store folders of both builds hold only a binary (`files/bin/repo-darwin-aarch64`, `sealed.json`), no Rust.
- No commit is recorded as the source. For e13d499a I read `d9a463a0f42` (21 Dec 00:17); for 48ceffa6 `fc3819f4fcd` (23 Dec 04:03). Checked against symbols and strings of the binaries: e13d499a also holds some newer daemon text (seal recheck, walk trust) that is in `a654c062bcc`; 48ceffa6 lies between `a654c062bcc` and `fc3819f4fcd`. **Line numbers below are of `d9a463a0f42` and may be off where the build differs.**
- Paths are under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/`.

## Measured (about 18:35 to 18:45)
307 paths: every newest put of the last 3 h without a base (207) and 100 sampled with one. Compared by sha256 with `mesh read`.

| Machine | new: current / not | edits: current / not |
|---|---|---|
| g1-m16 | 205 / 2 | 98 / 2 |
| g1-m08 | 199 / 8 | 95 / 5 |
| g1-m10 | 87 / 120 | 41 / 59 |
| g1-m18 | 99 / 108 | 51 / 49 |
| g1-m15 | 99 / 108 | 49 / 51 |
| g1-m03 | 59 / 148 | 35 / 65 |

- "Not current" edits mostly still hold exactly the base (m10 50 of 59, m18 41 of 49). A check that only asks whether the file exists counts them as arrived.
- It is an age limit, not a kind of file. m18 has everything older than about 75 min and nearly nothing younger than 45 min, new and edit alike; m10 about 90 and 60; m03 about 105.
- `log` of m10, 16:58 to 17:43 UTC: turns of 81 to 287 s; `publish` 70 to 254 s, `hot` up to 139 s, `follow` 1.5 to 16 s; `Applied` 1 to 64 changes per turn.
- Free disk at about 18:25: m03 3.2 GiB, m16 12.3, m07 13.5, m18 19.2, m15 24.2, m10 25.1, m08 27.1, m21 74.

## 1. From journal to disk (read in the source)
1. `⚙️engine/🦀️.rs:228-330`: journals are read and folded in slices; what does not fit waits in `pending`, and no new read is asked until it is empty. A winning event puts the path into `queue` (in `fold_admitted`).
2. `🔄️engine-refresh/🛬️follow/🦀️.rs:72-79`: the apply order (`follow_plan`, up to 65,536 paths, newest first) is ranked **only when the old plan is used up**. Later arrivals are not in it.
3. Same file `:101-107`, `:156`: a bounded turn stops after its slice (at least half the slice for applying), and keeps the rest of the plan.
4. `🏃️daemon/🦀️.rs:291-303`: `follow_slice` runs `follow_within` once (the loop condition is false after the first pass in `d9a463a0f42`). The slice is 500 ms, 4 s from 2,000 queued, 20 s while draining (`:278`). It is called once per working turn (`:498`).
5. `🛬️engine-follow/🦀️.rs:392` `put`: a missing file with no register row goes straight to the blob copy and rename. **No git question, no hold for new paths.**
6. Holds that do exist, none specific to new files: disk reserve (`🔄️engine-refresh/🛬️follow/🦀️.rs:117`, reserve about 4.3 GiB on these volumes); change sets (`🛬️engine-follow/🧳️sets/🦀️.rs:24-137`, released 300 s after first sight if incomplete, 900 s by age at the latest); packs still copying.

So the condition is **per plan and per turn**, not per file and not per walk. An edit waits like a new file, unless its path already stands in the running plan, in which case the plan installs the newest version.

`resumed (gap)` (`⚙️engine/🦀️.rs:835`) only moves the moment used to judge the machine's own stale writes. It does not delay receiving. The walk only publishes.

**Inferred, not measured:** the frozen plan is the cause of the age limit. A second candidate gives the same picture: journal batches drained over many turns (step 1). Queue length and `pending` cannot be read with the mesh verbs.

## The 9.5 GB pack of 18:12:07
- Measured: `pack-917a03c9….pack`, 9,948,497,255 bytes (its index 97 MB at 17:45:54).
- It cannot explain files missing before 18:12 (sent 17:38, missing 17:58 on m18). The second reason is the one above.
- Read: a missing pack ranks behind working-tree files (`🛬️engine-follow/🦀️.rs`, `select_behind`), is copied one chunk per turn (`🛬️materialise/🧱️partial/🦀️.rs:94-124`), and needs room for the whole rest (`:122`). Below about 14 GiB free it is refused as `no-room` and only it waits (by the figures: m03, m16, m07). Below about 4.3 GiB (m03) every file that needs room waits.
- Not measured: how much of a turn the chunk costs, and who holds the pack.

## 2. What costs the time in `publish`
- Read (`🔄️engine-refresh/📮️publish/🦀️.rs`): `history::history_holds` reads every journal segment **per path** (`:307`, `:338`); `stored_shas` (`:277`, `:284`) and `stored_put_paths` (`:190`) read all of them per call; `path_journal` indexes all of them once per call (`:355`, `:385`, `:426`). Each local file is stored as a blob again before it is judged (`:275`, `:281`). The journals were 320 MB on 28 December, read over NFS.
- git: the whole-history name question (`:407`, 10 s at most, once per call, `🌿️git/📚️committed/🦀️.rs:15-32`) and per-path blob questions within 10 s (`:421`). Alone this cannot make 100 to 250 s.
- Calls per turn: watched paths (`🏃️daemon/🦀️.rs:429`), authority (`:436`), hot (`:453`), walk chunk of 2,000 (`:472`).
- m10 logs `Published 9 change(s) after 25,000,000 ms` and similar: the same paths are held and judged again for hours.
- **An inbound new path does not trigger git.** A file not on disk is skipped. Only a local file without a head is asked about.
- Inferred: the journal reads are the main cost. No profile was taken.

## 3. Build 48ceffa6
| Part | e13d499a | 48ceffa6 |
|---|---|---|
| git question about new names | all names of all history | only the names asked (`tip_of` symbol; `committed_paths` of `fc3819f4fcd`) |
| sending | one pass, no bound | rounds in slices (`judge_round`, `publish_slice`), `publishTurnPaths` |
| journal reads | `history_holds` per path | gone; index (`path_contents`) |
| follow per turn | one slice, 500 ms normally | `fc3819f4fcd` gives follow as long as publishing took, up to 20 s, and loops (`follow_budget`). **Not provable for this binary** (small function, inlined) |
| apply plan, holds | as above | `follow_within` unchanged: the frozen plan stays |

Sending of new files: it should cure most of it. Receiving: it should cure it too, by much shorter turns and, if `follow_budget` is in, much more apply time. m16 is current (measured), but one machine is not proof, and its `publish` is cheap for reasons I did not separate from the build.

## 4. Outside the binary
| Thing | Read | Again without restart | Effect and risk |
|---|---|---|---|
| Pace, slices, limits, disk reserve, set times | compiled in (`include_str!`, constants) | no | nothing to set |
| `.git/config` of the machine | by every git call; global and system config are pinned away (`🌿️git/🏃️runner/🦀️.rs:82-89`) | yes | e.g. `core.deltaBaseCacheLimit` may shorten the git question. No effect on following. Small share of `publish`; memory use |
| `.cache/f/sync.json` | each poll | yes | off stops both directions |
| `.cache/f/gates/sets/<id>.json` | per set | yes | can only hold a set |
| `.gitignore` | each pass | yes | changes what is shared; dangerous, no help |
| `SEMIO_FLEET_SIDECARS`, `SEMIO_FLEET_MESH_DIR` | at start | no | no pacing |
| `--walk-seconds` | at start | no | walk only |

I found **no policy file or variable read at run time that changes follow speed.** Indirect help only: less inbound traffic, and fewer endlessly held files on the receiver (shorter `publish`).

## 6. One named file at once, without restart, resync or healer
| Candidate | Result | Risk |
|---|---|---|
| Hint file (`🏃️daemon/📨️hints/🦀️.rs`, taken at `🏃️daemon/🦀️.rs:412`) | **no**: it only publishes the named paths; a missing file is a no-op | for an older local file it can push a judgement on it |
| Second put of the same path | **no**: the plan is not re-ranked; it helps only if the path is already in the plan, which then installs the newest | a rival version if sent from a stale copy |
| Authority or reassert request (`🔄️engine-refresh/🏛️reassert/🦀️.rs:18`) | **no**: republishes what the machine already holds | can put an old text on top |
| `release-queue.jsonl` (`🔄️engine-refresh/🛬️follow/🦀️.rs:172`) | **no**: folds into the same queue | bypasses a stale hold: old over new |
| Conflict resolution `take-theirs` (`🛬️engine-follow/🦀️.rs:238`) | copies at once, **only** for an already open held conflict | overwrites the local text (kept under lost) |
| Mesh verbs (`ping status stopped resume restart-replica restart-ready rebaseline sync-on sync-off adopt collect reap end-orphans log listing sweep-lost read lost service`) | **no** verb fetches or writes a named file | |

So there is **no way through the sync.** The only one is outside it: a process on that machine copies the head blob to the path. By the source the follower then finds equal bytes and takes it as applied, and publishing holds it meanwhile (`📮️publish`, `manifest_queued`). No mesh verb can do that. Risks: overwriting an unsent local text; writing a head already superseded; if the event is not yet folded there, the file looks new and is judged for sending.

A replica restart would drop the plan (it is not saved, inferred) and rank newest first. It was excluded and not tried.

## 5. Cheap check on a machine
1. `repo fleet mesh call <origin> read` for about 20 paths sent at known times, new and edited, and compare **sha256** (for edits against the base too). Expected: one age limit, both kinds alike. Refuted if edits younger than the limit are current while new files are not.
2. `… log`: `Applied N` against the `slow-turn` lines. Small N once per long turn supports the explanation.
3. To tell plan from reading lag: send one file, then watch when the limit passes it. A frozen plan moves the limit in jumps (one plan finished), a reading lag moves it smoothly.

## Confidence
- Edits are late too: high (measured).
- Long turns from publishing starve applying: high (log and source).
- The frozen plan in particular: medium.
- Build 48ceffa6 cures it: medium.

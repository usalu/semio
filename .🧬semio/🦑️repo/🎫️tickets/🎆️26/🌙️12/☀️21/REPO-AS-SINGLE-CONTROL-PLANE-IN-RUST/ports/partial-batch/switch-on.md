# 🔌️ Conditions for switching sync on

**Replaced on 23 December by `../sync-chain/switch-on.md`. The text below is kept as history only.**

**State 23 Dec: not ready. Leave sync off on every machine.**
Sync stays off until every box is checked. Switching it on is a person's decision.

Sections 1 to 6 are from 22 Dec and are rewritten when the chain in `../sync-chain/` is tested. Until then:

- **These commands do not exist yet in the installed `repo`:** `repo replica sync --on|--off`, `repo replica sets release|withdraw`, `repo replica rounds release`. They are being written as native commands. Do not rely on them in an emergency.
- The patch list in section 1 is replaced by the chain in `../sync-chain/`.

## 0. Before the first switch-on

- [ ] **No old daemon runs anywhere.** Every machine that still runs an old daemon is updated or its daemon is switched off. An old build ignores the new rules and would go on writing.
      Reason besides that: the automatic drift repair of the live TypeScript daemon publishes old files as new when a journal is cut off or an origin is missing (reproduced on 23 Dec with a made-up store; repair in the chain).
- [ ] The new build uses a new store root that old builds cannot reach (`../sync-chain/switch-design.md`). Its four proofs are green.
- [ ] The dry plan of the seeding was read by a person. Seeding the real store is a step of its own.
- [ ] `sync --on` refuses while a known machine has not shown the new build, and names it.
- [ ] After "off", no file of the shared tree is written and nothing is published; an operation under way ends within 5 seconds. Shown for TypeScript, except for one file whose writing takes longer. Rust: written, not compiled.
- [ ] An automatic repair that cannot read the whole journal stops, says so in `repo replica status` and waits for a person.
- [ ] Every machine reads the content of its files once a day, also when size and time look unchanged.
- [ ] The release measurements on 700,000 objects have been run (release build).

## 1. Code in the tree

Apply in this order (the chain applies in a scratch copy of the tree; check again with `git apply --check`):

| # | Patch | What it does | State |
|---|---|---|---|
| 1 | `daemon-three-repairs` | new files before changed ones in one publication, epoch bump on discovery | not compiled |
| 2 | `history-one-rule` | one rule for a missing history set | TypeScript run, Rust not |
| 3 | `git-private` | nothing below `.git` is published or applied (slice 1) | TypeScript run, Rust not |
| 4 | `publication-order` | walks publish new, then changed, then gone | not compiled |
| 5 | `large-sets` | consecutive sets, nothing passes an incomplete set, no release by age | TypeScript run, Rust not |
| 6 | `tip-without-process` | the tip is read from the ref files | TypeScript run, Rust not |
| 7 | `restart-keeps-sets` | the open sets are state and survive a restart | nothing run |
| 8 | `stuck-sets` | machine, missing paths and command for a stalled set; release by the origin's record, by retirement or by `repo replica sets release`; restart, release and large-set tests | names checked, nothing run |
| 8a | `earlier-patches-tests` | two test files follow patches 2 and 5 (without it 5 tests are red: a fake `.git` with a broken HEAD now holds publication, the set counts have `stalled`) | TypeScript run |
| 9 | `fleet-status-stalled` | the same lines in `fleet status` (apply after turn 9) | names checked, nothing run |
| 10 | `stale-base` | a put that takes back work of another machine is noticed from one file on (kept under `lost/`, shown); 5 or more in one round hold the whole round until `repo replica rounds release <id>`; an unknown base never publishes over a head of another origin (`stale-base.md`) | see the report; Rust not compiled |
| 11 | `blob-proves-nothing` | bytes that no event carries are not published: change-set put and delete, and a put without an applied row, keep a held-back edit (applies after 10) | see the report; Rust not compiled |
| 12 | `open-admission-patience` | a lease acquisition that says nothing waits for the directory gate (one change from `g1-m15`, with its case) | see the report |
| 13 | `turn2-compile-fixes` | compile errors of turn 2; the daemon stage test is removed with the stage | Rust not compiled |
| 14 | `turn2-own-head` | a put over the own head publishes without a recorded base | Rust not compiled |
| 15 | `turn2-record-clash` | a kept file saved after the head is recorded as `clash` | Rust not compiled |
| 16 | `turn2-history-race` | the missing-history test removes the history file first | Rust not compiled |
| 17 | `turn2-inverted` | six cases follow "nothing below `.git`" | Rust not compiled |
| 18 | `turn2-plain-file` | four generic cases use a large plain file | Rust not compiled |
| 19 | `turn2-outdated` | two cases follow `stale-base` and `large-sets` | Rust not compiled |

Already in the live tree, outside this chain:

| Patch | What it does | State |
|---|---|---|
| `no-snapshot-while-off` (patch 13) | no code snapshot is sealed or promoted while sync is off; `status` and `fleet status` show it (`.cache/f/code-share.json`, English and German) | applied; TypeScript and Rust tests run. **Takes effect only with an installed build that contains it**: the running daemon is the installed binary and was not restarted for it |
| `git-time-limit` | time limit and notice for hung git runs; test helpers without a file system monitor | applied |
| `tmpco` | `core.fsmonitor` is not set in temporary checkouts | applied |

- [ ] After the install: with sync off, `repo replica status` shows that no code is shared, and no new seal appears.

Still to be written:

- [ ] `.git` removal slice 2: stage, linearise, pack gate, consolidator, HEAD comparison, repair-from-fleet.
- [ ] The dashboard list (a6e67790f0c130e19, turn 11; data shape in section 3.2).
- [ ] A case for a later save round in the engine and the measured delay (section 3.3).
- [ ] Returns counter in `status`.
- [ ] Local journal copy in `.cache/f/journal`.

## 2. What must be green

- [ ] Rust, all crates of the replica (`replica-git`, `replica-journal`, `replica-engine`, `replica-engine-refresh`, `replica-conflicts`, `replica-daemon`), tiers and boundary: no failure.
- [ ] The epoch test, 4 parallel runs of 25 repetitions each: 0 failures in 100 (before patch 1: 4 in 100).
- [ ] The `replica-git` linearise test (hung once): 20 repetitions, or removed with slice 2.
- [ ] TypeScript: replica main, change sets, change-set status and resume, merge probe, tiers, history tip.
- [ ] TypeScript, red before and after my patches: see the report (`publish-base` is green).
- [ ] Python oracles of tiers and replica.
- [ ] `check-undefined-names.ts` over every changed TypeScript file.

## 3. Cases that must exist and pass

### 3.1 Restart

| Case | Expectation | Where |
|---|---|---|
| Restart while a set misses a member | none of its files applies | patch 7, `a_restart_keeps_an_incomplete_set_closed` |
| Table saved and loaded | same members, same verdict | patch 7, `the open sets survive a restart` |
| Restart in the middle of 5,000 files (20 sets) | no set applies before all earlier ones are complete | patch 8, `a_restart_in_the_middle_of_5000_files_applies_none_of_them_too_early` |
| Process ends between reading events and saving state | the events are read again, the table is rebuilt | the same test, second pass |

Finding: without patch 7 the table is lost on restart while the queue is restored, so the waiting members apply one by one. This is so in the present tree too.

### 3.0 Stale base (condition for switching on)

| Case | Expectation | Where |
|---|---|---|
| 17 Dec: a round writes earlier versions back over another machine's head | whole round held, files stay as written | patch 10, `publish-base.ts` |
| 22 Dec 05:45: a round of new content without the lines the head added | held | the same |
| Release of a held round | publishes, replaced content under `lost/` | the same |
| 1 or 4 such files | publish, replaced content under `lost/`, shown | the same |
| A round that keeps what the head added | publishes, nothing noted | the same |
| Base unknown over a live head | held, never published as new | patch 10, both publish paths |

### 3.0a Right after switching on

- [ ] Look first at the sidecar files that come in through sync: `🛰️sidecar/🚦️ready/🧬️schema/🔣️.json`, `🛰️sidecar/🚦️ready/🟦️.ts`, `🛰️sidecar/🟦️.ts` (held stages and reinstall brake of `g1-server`; they need `build/✋️holds`, `ports/incoming-merge/judged.md`).
- [ ] `.cache/f/rounds-held.json`: restored files that equal an earlier version hold their round; read the list before releasing.
- [ ] For the author, not changed here: `unit-cache/🔐️compiler-delivery` (another machine replaced the frame protocol by an owner-supplied delivery).

### 3.2 Stuck set

| Case | Expectation |
|---|---|
| Incomplete for 299 s | waiting, not listed |
| Incomplete for 300 s | listed in `fleet status` and in "for you" with origin machine, missing paths and one command |
| Origin replaces every missing member by a later event | released by that record, no person |
| Origin withdraws the set | released by that record, no person |
| Origin is retired | released by the retirement record |
| A person releases it | `repo replica sets release <id>` |

Data (schema `StalledSets`, `<checkout>/.cache/f/sets-stalled.json`, absent when nothing is stuck):

```json
{"version":1,"sets":[{"id":"<hlc>","origin":"g1-server","size":257,"seen":257,"missingCount":1,"missing":["path/a.ts"],"sinceMs":0,"command":"repo replica sets release <id>"}]}
```

An origin withdraws with `repo replica sets withdraw <id>` (writes `origins/<origin>/withdrawn-sets.json`); it does not do so on its own. A journal append writes the head once per batch, so a set is never half in the journal; what can be missing is content.

### 3.3 Order across save rounds

Found by reading the code: the publisher already does this. While a path is deferred (unstable or churning) the whole round waits, in that round and in later ones, at most 120 s (`heldSetMilliseconds`), and `status` names the path. The module hold additionally keeps back a module whose relative import target does not exist. Patch 8 adds the shared case (an importer saved in a later round).

| Case | Expectation |
|---|---|
| Module still being written, importer saved afterwards | both leave in one publication, module first |
| Module saved in round 1, importer in round 2 | module, then importer |
| A file that changes without end | the others leave after 120 s, the finding names the file |

Measure before accepting: delay from save to publish, median and 95th percentile, over one working hour of this checkout. Not measured: no run was allowed.

Not covered by any rule: a rename whose importers are saved only after the round that published the rename.

## 4. Machines

- [ ] Every machine whose origin is live in the store runs the same build with these patches. A receiver without it applies sets by age and loses the order.
- [ ] `g1-server` (Rust daemon, archivist) is updated first, with sync off there too.
- [ ] `g1-m03` (this Mac).
- [ ] Every other live origin in `repo replica fleet status`. One that cannot be updated is parked or retired first.
- [ ] The 43 differing files of `../../replica-restart-check.md` are settled by a person. Today 25 would move back (18 replaced without a copy, 7 merged; the 7 were confirmed with the TypeScript merger, not the Rust one).
- [ ] The private-key blobs in the store are decided by the user.

## 5. Switching on

1. One machine besides the archivist. Watch `repo replica status` for 30 minutes: no stalled set, no held-back burst, no conflict.
2. Then one more machine at a time.

## 6. Switching off again

On every machine: `repo replica sync --off --intent deliberate`. It writes `.cache/f/sync.json`; only a missing file means on. `repo replica sync --on` reverses it.

Switch off at once, on all machines, when:

- a file goes back to an older content without a person asking for it,
- anything below `.git` changes through the replica,
- a set stays stalled and nobody can name why,
- the daemon restarts in a loop.

What the replica replaced is under `.cache/f/lost`. Do not delete it while the cause is open.

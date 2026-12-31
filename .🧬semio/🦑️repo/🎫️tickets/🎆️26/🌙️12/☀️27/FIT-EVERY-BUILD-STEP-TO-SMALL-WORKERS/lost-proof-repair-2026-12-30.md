# 🔏️ Mesh: a lost round goes only when the store can still give it back (order of the main session, 30 December, 06:13)

**To build as a stage that is NOT landed** (mesh; waits for the user's yes). After lost-work-never-expires, the overlays and TypeScript 7. Due before 4 January 2027, 22:00, when the hold on the store's compaction ends.

- **Today** (`🕸️mesh/🚨️emergency/🧽️reclaim/🟨️.mjs`, lines 89 to 200): the checksum must stand in a journal as a PUT. Whether the store still has the content is not asked. The kept file is compared by size only (`🧺️lost/🟨️.mjs` line 129).
- **Wanted:** the store still holds each content under its checksum, and the kept file is read and compared by checksum.
- **Red on live:** a published text whose content the store no longer has must stay. Second case: a kept file of the right size with other bytes must stay.
- **Nobody touches `compaction.lock`** in the store, no agent and no test: a file made or deleted in it ends the hold.

## Built, 30 December

Stage `~/.local/share/semio/lost-round-goes-only-when-the-store-has-it-stage`, **NOT LANDED: mesh, waits for the user's yes**. Companion `lost-round-goes-only-when-the-store-has-it-RED-ONLY-stage` holds only the new tests over live's code (never land).

`M` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh`.

### The rule now (emergency tier of the mesh)

A round goes only if it is old enough, unheld, and: the folder holds nothing but the manifest and the kept file; the kept file is READ and hashes to the manifest's digest; a `put` event names that digest (as before); and the store's blob under that digest is READ and hashes to its name.

**Why the blob is read (read in code):** existence under a content address is not proof. `📒️journal/🟦️.ts` itself rehashes an existing blob before it trusts it (`intact`, "one that does not hash to its name is replaced"), and has `repairBlobV1` and `copyVerifiedV1` returning `corrupt`. Only the blobs named by old rounds are opened, smallest first, within a time limit.

New reasons, each a row in English and German with count, size and samples: `content-missing`, `content-differs`, `kept-differs`, `kept-unreadable`, `extra-files`, `cancelled`. `store-unreadable` and `scan-timed-out` stay.

Limits: `Policy.disk.emergency.lostHeld` (blobs 4 s, kept files 4 s, journal 4 s as before). The store question runs in a child process that is killed 2 s after the time of both checks, because a hung mount blocks a system call that no in-process deadline can end.

### Other places that delete set-aside texts (read)

| Place | What it does | Converted |
| --- | --- | --- |
| `M/🚨️emergency/🧽️reclaim/🟨️.mjs`, `reclaimLeftoversV1` (mesh tier `replica-leftovers`) | removes old rounds below `.cache/f/lost` | yes |
| `🤝️shared-worktree/🛡️resilience/🟦️.ts:628` `pruneLostV1`, called by `🔁️replica/🟦️.ts:4453` `maintain` | **removes rounds older than `retentionDays` (14, `🗺️topology/🔣️.json`) with the OLD proof (a `put` event only; store content never asked; kept file by size). Runs by itself in the TypeScript replica's maintenance, so it has the same hole.** | no, outside the mesh |
| `📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🟦️.ts` (`removeBoundEntriesV1`, bound `replica-lost`) | collector `manual`; skips every `🛟️work` place: measures only | nothing to do |
| `🧹️cache-gc/🏃️runner/🟦️.ts:366`, `🔢️inode-pressure/🟦️.ts:58` | ask `requireNoWorkV1` and refuse `f/lost` | nothing to do |
| `🧺️fleet-collect/🧹️leaked-images/🟦️.ts:94` | does not descend into `🛟️work` places | nothing to do |
| `sweep-lost` (`lostSweepV1`) | MOVES files into `.cache/f/lost`; deletes a source only after a cross-volume copy | not a removal of set-aside texts |

Rust twin: none. `🕸️mesh/🦀️.rs` has no rule about `lost`; no Rust code found that prunes it.

`⚡️caching/💾️storage/🧾️ledger/🛟️work` was read: it keeps the general collectors out by path. The mesh tier and `pruneLostV1` are the two removals that do not go through it; the stage does not repeat it.

### Risk that stays (inferred)

"The store holds it now" is not "the store will keep it". A blob that only an old `put` event named (superseded, folded into a snapshot) is removed by a later compaction (`reclaimBlobsV1`, after `safetyHours`). A round removed today on the strength of such a blob has no copy left after that compaction. Rounds still present then stay (`content-missing`). Not addressed: it needs either the blob to be referenced by the newest snapshot, or no removal at all.

### Tests (measured, macOS, bun, `bounded-stage-test.sh` with `BOUNDED_MEMORY=512`)

"Live" = the RED-ONLY stage: live's code and live's existing tests plus only the new test file, fixture and oracle.

| Test file (below `M`) | Stage | Live |
| --- | --- | --- |
| `🧺️lost/🧪️tests/🗄️held.test.ts` (new; Python oracle `🐍️oracle/🗄️held.py`, 48 checks) | 0 (13 pass) | **1** (4 pass, 6 fail, 3 skip: need functions live lacks) |
| `🧺️lost/🧪️tests/🗃️rounds.test.ts` | 0 | 0 |
| `🚨️emergency/🧽️reclaim/🧪️tests/🟦️.ts` | 0 | 0 |
| `🧺️lost/🧪️tests/🟦️.ts`, `🗃️legacy.test.ts` | 0, 0 | 0, 0 |
| the 16 `🧪️tests/*.test.ts` of the mesh | all 0 | all 0 |

Red on live: (a) content gone from the store, (a) store content with other or fewer bytes, (b) kept file of the right size with other bytes, a second file in the round, blob folder missing or blob check out of time, and the rows per reason.

Two existing fixtures changed because they claimed "published" with no content in the store: rounds `a2` and `a8` of `🗃️rounds.json` now have their blob (`where: both`), and the reclaim test "lost-and-found rounds and run records" writes the blob.

**Not run:** `🧪️tests/🟦️.ts` of the mesh and `🚨️emergency/🧪️tests/🟦️.ts` (banned by `check-banned.py`), so the schema edit is not checked by the mesh's main test; `🧪️tests/🦀️.rs`; no type check; no Rust compile; no run of the child process under Node (only bun); nothing on Linux or Windows; no mesh verb, no worker, not the real store.

### Checks (measured)

- `native-inputs.py`: 1 of 9 files goes into the native repo, `M/🧬️schema/🔣️.json` (`include_str!` of `M/🦀️.rs`). The Rust side reads it as untyped JSON (read), so the new key and messages should not break it (inferred).
- `sync-digest.ts`: 2 of 9 files are in the sync digest (4170 files): `M/🚨️emergency/🧽️reclaim/🟨️.mjs`, `M/🧬️schema/🔣️.json`.

### For landing (read)

- `meshGateVersionV1` stays 41. Whoever lands decides on a bump, so that installed gates take the new text.
- A cancel is heard between rounds and between chunks of the kept files, not while the child asks the store: at most about 10 s.
- The limits are per pass over the oldest 2000 old rounds (`maximumCandidates`, as before). Rounds that now stay for good occupy those places.

### Second stage: the maintenance of a sync (30 December)

`~/.local/share/semio/prune-lost-only-when-the-store-has-it-stage`, `after` the first stage, title "held: native input and sync digest" (so is the first now). Companion `…-has-it-RED-ONLY-stage`: only the new tests over live (never land).

- `pruneLostV1` (`🛡️resilience/🟦️.ts`) now removes a round only on the same proof, made by the same functions. The second implementation of the proof (`publishedDigestsV1`, `lostRoundVerdictV1` and the rest) is gone.
- The shared part lies in the mesh folder (read: the gate runs from a copy of that folder and can import nothing outside it; sync code already imports from the mesh in `🗺️topology/🛠️service`). New `M/🧺️lost/🔏️prune/🟨️.mjs`, imported statically by `🛡️resilience` so that it is part of the sealed code.
- The sync never waits for it: `maintain` in `🔁️replica/🟦️.ts` does not await the pass; the reading runs in a child process that is killed after 14 s or when the daemon's signal aborts; anything unclear removes nothing.
- At most 64 rounds per pass (`lostPrune` in the mesh schema), a window that moves on every hour: with hourly passes every round is asked about once in ceil(n/64) passes (inferred; 150 rounds in 8 passes measured).
- The sync says nothing about the rounds it keeps. Only the emergency tier reports reasons.

| Test file (below `🤝️shared-worktree`) | Stage 2 | Live |
| --- | --- | --- |
| `🛡️resilience/🧪️tests/🗄️lost.test.ts` (new, vectors and Python oracle of `🗄️held.json`) | 0 (10 pass) | **1** (1 pass, 5 fail, 4 skip) |
| `🛡️resilience/🧪️tests/🟦️.ts` (blob added to its "published" rounds) | 0 | 0 |
| `M/🧺️lost/🧪️tests/🗃️rounds.test.ts`, `🗄️held.test.ts` | 0, 0 | 0, stage 1 |
| `M/🚨️emergency/🧽️reclaim/🧪️tests/🟦️.ts` | 0 | 0 |
| `🔁️replica/🧪️tests/🔒️boot-schema-reads.test.ts` | **1** | **1**, the same four findings (`Finding.properties.en.maxLength`, not from these stages) |

Measured checks: `native-inputs.py`: 1 of 15 files (`M/🧬️schema/🔣️.json`). `sync-digest.ts`: 4 of 15 (`🛡️resilience/🟦️.ts`, `🔁️replica/🟦️.ts`, reclaim `🟨️.mjs`, mesh schema); the new `🔏️prune/🟨️.mjs` is not counted by the tool because it is new, and joins the digest through the import.

**Not run:** no replica daemon, so the changed `maintain` call is not exercised by a test; no type check; nothing on Linux or Windows.

### Third stage: a put counts only up to the head (30 December, change 036)

`~/.local/share/semio/published-counts-only-up-to-the-head-stage`, `after` the second stage, **held like the pair**. The pair itself is unchanged (measured: checksum over every file of both stage folders before and after).

- Only product change: `reclaimPublishedV1` (`M/🚨️emergency/🧽️reclaim/🟨️.mjs`), the `.mjs` hunk of 036. It reads each origin's segments only up to its `head.json`; no head means nothing published; a head that is not clear is `store-unreadable`. Both gate and sync use this function.
- Cases: two rounds in `🗄️held.json` (put behind the head in the head segment; put in a segment after it), scenario `head-not-clear`, an `(e)` test in `🗄️held.test.ts` and `🗄️lost.test.ts`, head-aware `🗄️held.py`, and 036's cases in `🗃️rounds.test.ts`, `🗃️rounds.py`, reclaim `🟦️.ts` and resilience `🟦️.ts`. All test files now write `head.json`.
- **Defect of the second stage found and mended here:** its `🗄️lost.test.ts` wrote the journal as one line (a doubled backslash), so the put events were not separate lines. Its results still held for the content and kept-file cases (the digests were found in the one line), but it did not test a real journal. The third stage writes real lines. The pair was not touched.
- Companion `published-counts-only-up-to-the-head-RED-ONLY-stage`: the new cases over the pair's `.mjs` (never land).

| Run | Result |
| --- | --- |
| `🗄️held.py` alone | 70 checks, 0 failures |
| `🗄️held.test.ts` on the third stage | exit 0 (15 pass) |
| `🗄️lost.test.ts`, `🗃️rounds.test.ts`, reclaim `🟦️.ts`, resilience `🟦️.ts` on the third stage | **not run** (run ended on the hold for the hub's memory) |
| all five on the red-only stage | **not run**: red on the pair is not shown yet |
| `M/🧪️tests/🟦️.ts`, `M/🚨️emergency/🧪️tests/🟦️.ts` (first stage, hub slot) | **not run**: my queued run was stopped to make room for the light runs, to be queued again |

### After the hold (30 December, afternoon); all runs on the hub

**Third stage, measured.** Stage: `🗄️held.test.ts` 0 (15), `🗄️lost.test.ts` 0 (11), `🗃️rounds.test.ts` 0 (9), reclaim `🟦️.ts` 0 (20), resilience `🟦️.ts` 0 (46). Red-only (pair's `.mjs`): held 1 (3 fail, the `(e)` cases and the rows), lost 1 (2 fail), rounds 1 (2 fail), resilience 0; reclaim failed on its Python oracle there, then passed 20 of 20 when run again, see below. The new cases are red on the pair.

**Second stage repaired.** Only `🛡️resilience/🧪️tests/🗄️lost.test.ts`, line 28: the journal's separator was `"\\n"` and is `"\n"`. File sha256 `d8cac65302cf…` to `f78d4e0f197c49045543082b03e33d20be33f97d73e6f3781c449c8e6eea55ea`. Folder checksum (sha256 of the sorted `shasum -a 256` list of every file): `0adc7bb86ebb37efa8958d62746d1cd8edf2249618104bf47053017b7bc2e824` to `f8a656a714890fc19f50a263fa6fa13d1cb0daee5ac365c4aeb7d5907eeac7c6`; first stage unchanged `f83e872d7db5b976709ae89f379dc05f079b02eddf5f468addfd77f2a8472999`. With real lines: stage 0 (10 pass), red on live (5 fail). The third stage's recorded base of that file was moved to the new text.

**Earlier light runs against live's text** (mirror builder as it was during those runs, rebuilt, then `leaves-the-copy.py`): first stage and its red-only: 0 live texts of changed files. Second stage: **4 reached** (`🛡️resilience/🟦️.ts`, `🔁️replica/🟦️.ts`, mesh schema and one more), so its first run is not evidence. Second red-only: 0. Run again with today's builder (0 reached): rounds 0 (9), resilience 0 (46), held 0 (13), boot law 1 (as before), lost 0 (10), reclaim `🟦️.ts` **1**.

**Python oracles not covered by that check:** the reclaim folder's `🐍️oracle` is a linked folder in the mirrors (started through `join(here,…)`, which neither builder follows), so it reads LIVE fixtures and schema. Run over the staged schema in a folder of its own: exit 0 for the first and third stage (measured). In the mirrors it fails intermittently with `PermissionError: Operation not permitted` opening the schema through the link (traceback seen once; cause of the refusal not known). The reclaim file passed on the second stage's first run and on the third stage, and failed in every later run on the second stage.

**Main mesh tests:** not run yet, waiting in the hub slot without priority. `test-on-m16.py` not used: the ban list forbids the mesh file on workers and allows the emergency file only as one supervised run by lean-builds.

### The two main mesh tests in the hub slot (first stage, `repo stage test`, without priority)

| File | Result |
| --- | --- |
| `M/🧪️tests/🟦️.ts` | **exit 1**: 52 pass, 5 fail, 2 skipped (129.99 s) |
| `M/🚨️emergency/🧪️tests/🟦️.ts` | **not run**, exit 5: the runner refused it ("only one supervised run by lean-builds on live's text"; it names `SEMIO_TEST_FILE_SUPERVISED`). I did not set it: that switch lifts a guard, and the allowance names live's text, not a stage. |

All five failures are about retiring build images (held or removed, remnants of retired images). The stages touch no image code (read), so they are probably not the cause (inferred). **Whether live fails the same five was not measured**, so "no worse than live" is not shown for this file.

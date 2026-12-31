# One old pack goes: trial with made-up packs (31 December 2026)

Nothing was carried out for real, nothing landed, no other machine asked. Pack: `pack-7f7b76c2…` (`.pack`, `.idx`, `.rev`), 8,619,316,432 bytes = 8.03 GiB.

## Answer

**Is there a safe way on live's text? Not shown.** A way is shown on the **TypeScript** engine of live. The fleet runs the **native** program; its Rust tests are written but **none has run** (the app closed while the compile ran; after that the hub had 23 GiB free, below the stop of 25).

**The way (worker way):** one Mac that still holds the register rows deletes the three files, with the stem on its own `retire` list. The hub is not touched, its 299 paused deletions stay paused, no intent is needed.

| Question | Answer | How sure |
|---|---|---|
| 1. Does exactly the one pack go and nothing else? | Yes: the sent list is exactly `.idx`, `.pack`, `.rev` of that stem. No note of the paused remainder went out; the hub sends nothing afterwards. | measured on TypeScript, not on Rust |
| 2. Is the way back byte for byte? | Yes: on the hub, on the sending Mac, on a receiver and on a Mac that joins later. From the hub and from the sender. | measured on TypeScript, not on Rust |
| 3. Free disk on a Mac like g1-m03? | Removing: none (three events, no room check for a deletion). It frees 8.03 GiB. g1-m03 had 8.52 GiB free at 13:59 (its `host.json`). Way back: at least 8.03 GiB free, and 8 GiB download. A Mac **without** the new pack needs 9.37 GiB to take that in; g1-m03 would not have it today and would keep the old one. | sizes measured; "no room check" read; the apply peak not measured |

## The situation (checked again about 14:00)

- Store (snapshot of 31 December 03:31 plus journals): `.pack` and `.idx` put by g1-server, `.rev` by g1-m05, all live. Measured.
- Hub disk: only the `.keep` of that stem. Measured.
- Hub register (`state.ckp`, names of `book.pages`): `.keep` yes; `.pack`, `.idx`, `.rev` **no**. Measured. Script: `typescript/rows-check.py`.
- The hub's sync restarted (pid 96577) and shows the pause of 299 again. Read (`delete-audit.jsonl`).

## Cases

Paths: stages `~/.local/share/semio/one-old-pack-goes-trial-CHECK-ONLY-stage` and `…-changed-CHECK-ONLY-stage`. TypeScript trial: `typescript/trial.ts` in the first (run with `sh run.sh`); its full output is `typescript/out.log`. Rust: `⚙️engine/🧪️tests/📦️one-old-pack.rs`, names start with `one_pack_`.

TypeScript, last run: **exit 0, 0 failed checks**.

| Case (TypeScript) | Seen | Rust test (**not run**) |
|---|---|---|
| Intent alone, hub without rows | sends nothing | `one_pack_intent_alone_sends_nothing_without_the_rows` |
| Retire list and intent, without rows | sends nothing | `..._retire_list_and_intent_send_nothing_...` |
| Files put back, no `publish` entry (the candidate) | sends nothing, **no rows appear** | `..._files_put_back_without_a_publish_entry_...` |
| Files put back with `publish` entry | 3 new puts; **4 with the `.keep` on disk** | `..._publish_them_anew_and_the_keep_with_them` |
| Then retire list, 3 intents of one exact file each | exactly 3 deletions, remainder paused, receiver loses the pack | `..._hub_way_...` |
| Worker way | worker sends exactly 3, hub sends 0 | `..._worker_way_...` |
| Worker without the retire entry; worker without rows | sends nothing | `..._worker_without_the_retire_entry_...` |
| Receiver with the new pack | loses the old one, keeps the new one byte for byte and all 400 notes | `..._receivers_of_the_three_deletions` |
| Receiver: new pack never arrived; new index never arrived | **keeps** all 3 | same |
| Receiver: new pack removed by hand **after** it arrived | **loses** the old one (TypeScript asks its register, not the disk) | Rust fixture expects "kept" (it asks the disk) |
| Receiver without rows | **keeps** all 3, frees nothing | same |
| Receiver that never publishes | journal stays empty | same |
| Receiver with another shared pack, without the new one | keeps | `..._another_shared_pack_...` (by reading, Rust on live **loses**) |
| Way back on the hub; from the sender | without `publish` entry nothing goes out; with it 3 puts; bytes equal | `..._way_back_...` (two tests) |
| Deletion record | names the three content hashes | `..._store_keeps_the_content_one_day_...` |
| Contrast: hub **with** rows, intent alone | TypeScript sends nothing; with the retire list, 3 | `..._with_the_rows_...` (by reading, Rust sends 3 **without** the list) |
| Forced proof brings rows back only with a `publish` entry | not tried | `..._a_forced_proof_...` |
| Receiver with too little room | not tried | `..._receivers_...` (`littleroom`) |

### Runs

| Run | Result |
|---|---|
| Rust, live text, `--lib` (my wrong target) | exit 0, **0 tests ran** (1 filtered) |
| Rust, live text, `--test scenarios` | cut off at 06:34 while compiling; no test ran |
| Rust, with the change of the older stage | queued, never started |
| TypeScript, first tries | exit 127 (wrong `bun`), exit 1 (import below), a short intent id, two of my runs at once in one folder, an empty folder that did not block an arrival |
| TypeScript, last run, alone | exit 0 |

To run the Rust tests (28 GiB free needed): `python3 -I <hub-slot.py> <session> /bin/sh <copy of typescript/rust-slot-step.sh> <stage name> one_pack_`. That script has `--test scenarios`. Test base hashes matched live at about 14:00.

## A finding beside the task: live's TypeScript engine does not load

`🔁️replica/🟦️.ts` (changed 31 December 10:08) imports `recordedContentsV1` from `🛬️materialise/🟦️.ts`, which does not export it. Measured: `SyntaxError: Export named 'recordedContentsV1' not found`. The trial adds a throwing stand-in in memory (`typescript/stub.ts`); only a rebaseline would call it. Somebody who works there should know.

## Order of steps for the real thing (worker way)

Not to be started before the Rust tests are green. M is one Mac other than the hub. g1-m05 put the `.rev`, so it had the files then; whether it has the rows today is unknown.

| # | Step | Touches | Does not touch | Check | Back |
|---|---|---|---|---|---|
| 0 | On M, read only: `rows-check.py` (all of `pack`, `idx`, `rev` True); new `.pack` 9,948,497,255 and `.idx` 97,473,364 bytes there; no publish pause on M; M's sync healthy | nothing | everything | the script's four lines | nothing to undo |
| 1 | Your yes | nothing | | | |
| 2 | On **every** Mac with the old pack, read only: new `.idx` present in full | nothing | | sizes | |
| 3 | On the hub: clone (`cp -c`, takes no room) the three store blobs to a folder outside the store | a new folder | store, sync, packs | three sizes and sha-256 | delete the folder later |
| 4 | On M: add the stem under `retire` in `.git/semio-packs.json`, keep the other entries | one local file, not shared | journals, files | journal of M unchanged | remove the entry |
| 5 | On M: remove exactly the three files, not the `.keep`. **This is the point of no quiet return: the deletions go to all Macs at once** | three files on M; three delete events | hub files, hub list, hub pause, every other path | journal `origins/<M>/segments`: exactly three `delete` lines; `deletes/<M>/`: one batch of count 3 | way back below |
| 6 | Watch free space and the hub's pause | nothing | | +8 GiB per Mac; hub still 299 paused | |

**Way back after step 5:** on M (or the hub): remove the `retire` entry, add the stem under `publish`, copy the three files from the blobs into `.git/objects/pack` (on the hub only as a clone). On the hub, move the `.keep` aside first, or it is published as a fourth file. Three puts go out, each Mac fetches 8 GiB and needs that room. Check by sha-256: `.pack` `880e5e6cd5e5…`, `.idx` `f3aed626ed8a…`, `.rev` `c024b66e4154…`. Before step 5 there is nothing to bring back.

**How long the store keeps the content** (read):
- The record of the deletion batch protects the three blobs for **24 hours** (`Trash.retentionMilliseconds`, delete breaker).
- A deliberate lock on the compaction holds until **4 January 22:00** (`v1/compaction.lock/README.md`); only you decide about removing it.
- After both, the next blob reclaim of the compaction (`reclaim_blobs`; automatic in the topology, safety age 3 h of the blob itself) may remove them: no newer snapshot names them. Step 3 keeps a copy that no rule removes.

## Dangers, the largest first

1. **The native program on the Macs has not been tried at all**, and it is older than live. All Macs get the deletion at once; there is no trial on one.
2. By reading, the native rule (`replacement_held`, live and installed source) lets the old pack go when **any other complete `.pack`** is there: a Mac with the new `.pack` and no `.idx` loses the old one and git there cannot read its history until the index is back. Step 2 is the guard. The held change of the older stage cures it; its tests have not run here.
3. A Mac whose register lost the rows, like the hub's, keeps the old pack and frees nothing. If M is such a Mac, step 5 sends nothing and M's files are simply gone on M.
4. **Do not let the hub get the rows back by accident** (a `publish` entry plus a restart or resync, or the files put back with that entry). By reading, the native hub then derives the three deletions by itself (`derive_retired_packs`), without the retire list, and any covering intent sends them.
5. The hub way (files back, `publish` entry, three new puts, then delete) works on TypeScript but is worse: more events, the hub's list and disk involved, a Mac without the files may start to download 8 GiB in between.
6. The way back depends on the blobs: see the dates above.

## What is measured, read, inferred

**Measured:** everything in the TypeScript column (packs of 1 and 2 MB, 400 notes, closed sandbox without network and without writes outside its folder); the situation above; sizes; free space of g1-m03.

**Read, not measured:**
- Native source on live: without rows neither the walk, nor `expand_retired_packs`, nor `derive_retired_packs` sends anything (both look the path up in the register). With rows, `derive_retired_packs` sends an own pack's deletions without the retire list. The brief's premise "only for a stem on that list" is therefore not the whole rule.
- Put back without a `publish` entry the files count as local to this machine (`pack_local`), and a proof skips them for the same reason.
- Compiled into which program: `derive_retired_packs`, `expand_retired_packs`, the retire rule and `replacement_held` are in the commits before 21 December (`cb12bded8d0`, `d9a463a0f42`). The hub's installed binary (`8c3af72f…`) holds the texts `retire-uncovered`, `retire-idx-missing`, `semio-packs.json`, `pack-incomplete` and not `delete-breaker-publish.json` (the pause is in memory only).
- **The Macs run another build, `e13d499a…`** (g1-m03, g1-m08, from their attestations). That binary was not read.

**Inferred:** that the Macs hold the rows (they hold the files and got them through the sync); that the lost rows of the hub came from dropping rows of files judged "not shared" (not proven).

## Not run, not verified

- All Rust tests, on live's text and with the change.
- The installed program, anywhere. No other Mac was asked: rows, pack files, `.git/semio-packs.json`, running engine.
- The way back with real sizes; whether applying 7.94 GiB needs more than the file itself (a fetch copy beside the staging file).
- No third-party check of the made-up pack indexes.

### The installed program in a closed scratch world (only on your word)

A copy of the installed `repo` binary; own `HOME`, store folder and two or three worktrees under one scratch folder, each with a hand-made `.git`; `sandbox-exec` that denies network and every write outside that folder (so no launch service can be registered); `repo replica seed`/`join`, then `repo replica run --worktree <scratch> --store <scratch store>` in the foreground, ended by its own pid. Open: whether the native program then starts helpers that expect the live checkout. It would need no compile and a few MB.

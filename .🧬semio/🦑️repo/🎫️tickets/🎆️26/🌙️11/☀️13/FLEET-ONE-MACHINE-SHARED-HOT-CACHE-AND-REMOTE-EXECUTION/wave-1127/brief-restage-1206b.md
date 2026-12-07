# 🔁 Restage wave 1206b: clear PC1 chain conflicts

PC1 fixed the precheck (`🧰️scripts/precheck/conflicts.py`, run from `🧰️scripts/H403`). It now simulates the whole queue in landing order. It reports 125 of 305 entries as not OK (see `result-PC1.md`). Every not-OK entry risks a refused hour-long land batch.

## Rules
- Read `brief-restage-1206.md` first. It describes the stage layout (stage.json + tree/ + base/ with hashes) and the restage technique: three-way merge of the stage change onto its predecessor's tree, then refresh base/ and base hashes in stage.json. Use the previous wave's results (`result-RS76.md`, `result-RS77.md`) as worked examples.
- Restage IN PLACE (keep the id and the stage dir). Then no `after` references need rewriting.
- Work strictly on the earliest conflict of each chain inside your slice first: a later entry is often only a knock-on of an earlier failed one.
- Rerun the precheck after every few restages: `python3 ../precheck/conflicts.py queue.txt 400 | awk '$2!="OK"'`. Your goal is OK for every entry in your slice.
- `live-gone` (the file was deleted on live) means: drop that file from the stage if its purpose is gone, or recreate it at its new live location. Decide by reading live.
- `chain-no-base`: the stage's base for a file matches no reachable version. Rebase onto the current chain tip of that file.
- A stage another lane is actively restaging (RS77: the MM1*/JH2b*/CM2a2 chain; RC1: RC1*) is not yours. Skip it.
- Prove each restaged stage with its own touched test files through `🧰️scripts/proof-slot.sh <lane> repo stage test <stagedir>`, or skip the proof and say so plainly if no slot frees within 20 min. Never claim untested work as proven.
- Queue edits only when unavoidable (e.g. dropping an obsolete stage). Re-read queue.txt right before writing, change only your lines, write a tmp file and `os.replace` it, verify by grep.
- No git writes, no worktrees, no sub-agents, foreground only. Logs go in `🗑️generated/<LANE>`; delete them at the end. Do not close the ticket.
- Record per stage: cause, resolution, proof, in `result-<LANE>.md`. Add one `<LANE> HH:MM (12/06): …` line to `coordination.md`.

## Rebase target

Do not guess the content your stage must sit on. From `🧰️scripts/H403` run
`python3 ../precheck/conflicts.py queue.txt --tip <stage-id> [<repo/path>...] --out <dir>`
(the stage must be queued; no files named = every file in its stage.json). It writes the simulated content of each file as it stands just before that stage lands, in the train's landing order (live plus every earlier queued stage, `after` respected), under `<dir>/<repo path>`, and `<dir>/bases.json` mapping path to sha256 (null = absent). Rebase your edit onto those files, copy each into the stage `base/<sha256>`, and set the same hash in `stage.json` `bases`. A stage that itself fails the precheck enters the simulation with its intended content, so restage the earliest conflicting stage first. Uncached; fixture `🧰️scripts/precheck/🧪️queue-fixture/run.sh`.

## Proof stage

From `🧰️scripts/H403`: `python3 ../precheck/conflicts.py queue.txt --proof-stage <id> [--before] [--for <repo/test/path>...] --out <dir>` writes a stage for `repo stage test` that applies cleanly on live and, on top of live, gives the simulated landing-order state up to and including `<id>` (`--before`: without it): `<dir>/stage.json` (version, id, lane, title, `bases` = live sha256 or null for new files, `deletes`), `<dir>/tree/<repo path>` and `<dir>/base/<sha256>` (live bytes). Files that equal live are left out. Tree files are hardlinked from the stages' own `tree/` when unmodified, base blobs are copies of live (never links), and nothing is held beyond the touched files.
`--for` keeps only the files that differ AND are in the closure of the named tests: imports (TS/JS import/export-from/require specifiers, JSON imports, `new URL("...", import.meta.url)`, Rust `mod x;` and `include_str!`/`include_bytes!`), plus the runtime files the tests spawn or read: any string literal in a test that is a relative path to an existing file (resolved against the test directory, e.g. `new URL("./🐍️.py",import.meta.url)`), and every file in the test directory and in its `🐍️*`, `🧫️*`, `🔣️*` subfolders; all read from the simulated content. If more than 512 files remain it exits 2 with an English and German message and writes nothing; name fewer tests. A stage that itself fails the precheck enters with its intended content, so run the plain precheck first. Uncached. Fixture: `🧰️scripts/precheck/🧪️queue-fixture/run.sh` (`proof.py`).

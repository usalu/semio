# Group 2: overview

What lands: `check-group-2c-a-stage` (167 files) and `check-group-2c-b-stage` (2 files: the view of the tool check reads live under the sealed image), both together.

Line numbers below are in `check-group-2c-a-stage/tree/…/📚️library/🏗️build/🚉️land/`. They are the code after this group has landed, not today's live code.

## The parts

| Part | Files | Tool files | Lines changed | of which programs, texts, schemas |
|---|---|---|---|---|
| [1 landings-day](1-landings-day.md) (incl. the 2 files of half B) | 131 | 47 | 6960 | 2135 |
| [2 land-stop](2-land-stop.md) | 24 | 15 | 664 | 269 |
| [3 taken-back gate](3-taken-back-gate.md) | 5 | 1 | 526 | 86 |
| [5 damaged-names guard](5-damaged-names-guard.md) | 9 | 3 | 182 | 86 |
| Total | 169 | 66 | 8332 | 2576 |

Part 4 (service environment) was taken out: it only deleted a variable that nothing sets any more. Its stages stay parked.

## Merge by default

### a) A conflict

- **Is anything written?** No. The landing returns before it builds anything (`🧭️flow/🟦️.ts:118`).
- **Are the texts and the place named?** Yes. The refusal names the path and three files with absolute paths: your text, live's text and the base (`🧭️flow/🟦️.ts:56`; `🟦️.ts:416`). Where no file holds a text, a copy is written to the landing cache (`🟦️.ts:399`). The JSON result has them as `conflicts` (`🧭️flow/🟦️.ts:117`).
- The line of the first conflicting place appears only in the progress output, not in the last lines (`🧭️flow/🟦️.ts:74`).
- **What must the person do?** Merge by hand. The simple way is to check the path out into a new stage, which takes today's live text and its hash (`🟦️.ts:159`), and to redo the change there. No command merges a conflict for you.
- **Exit code:** 2, refused (`⌨️command/🟦️.ts:151`).

**What still resolves by itself.** One side added lines beside the lines the other changed (`🟦️.ts:313`), and only if:
- in a program, the conflicting place holds only `import … from` and `export … from` lines;
- in a table named in the policy (`merge.tables`: `catalog.json` and the text catalogues), it holds only object members, and the result parses, holds no key twice and holds every key of both sides;
- or you pass `--resolve-added-lines`.

Edits of separate lines merge as `git merge-file` merges them.

### b) Is the merged text checked?

- **Yes, the merged text is what is checked.** The merge replaces the staged bytes (`🟦️.ts:420`), the overlay is built from them (`🧭️flow/🟦️.ts:140`) and the gates run in that overlay (`:147`). The taken-back and live-gap checks see it too (`:122`).
- **Bundle:** there is no bundle gate. The tool check only asks whether the repo tools still load.
- **Types:** the changed scripts, their importers up to 400 in all; importers beyond that are named as not judged (`🔬️typecheck/🟦️.ts:334`).
- **Tests:** the declared tests and the nearest affected ones, at most 24 per selection; what is left out is named.

**If live moves again between the check and the writing:**
- A staged file moved: up to 3 rounds merge again and run the touched gates again (`🧭️flow/🟦️.ts:160`). Under the locks a moved base sends it back to that loop (`:209`) or refuses (`:214`).
- A file the gates read but the stage does not hold moved: it is checked again only inside those rounds. **After the third round, or after the last check, the landing goes on all the same.** It then says so: the number of files and the first ten paths, neighbours of the landed files first, in the last lines, as `drifted` in the JSON result and in `landings.md` (`🧭️flow/🟦️.ts:216`, `🔁️recheck/🟦️.ts:202`). Nothing checks them again.
- **A batch has no rounds.** It is judged once; before the apply it names what changed (`🧺️batch/🟦️.ts:245`) and refuses a stage whose own base moved (`:250`).
- A direct edit of live takes no lock, so it can land between the last look and the write. The read-back afterwards looks at the landed files only.
- A change between the building of the overlay and the recording of the inputs is not seen.

### c) Is the person told that something was merged?

- **Which file:** yes, while it runs and again in the last lines (`⌨️command/🟦️.ts:65`), and as `merged` in the JSON result.
- **From which landing:** when a record names it. First the rollback points of `repo land`, then `.cache/f/landed-recent.json`, only if the file was not written after that entry; otherwise "unknown" (`🟦️.ts:323`). The time is that record's, else the file's.
- **In the record of the landing (`landings.md`):** **no**, merged files are not marked there.
- **In the stage folder:** **no**.

### d) Two changes that fit as text but not in meaning

**Nothing catches this as such.** Only the gates can, and only as far as they reach:
- a type error in a changed script or a judged importer;
- a failing test among the declared and selected ones.

A wrong meaning that no type shows and no selected test covers lands. That includes texts, JSON and policy files that no test reads. No person looks at the merged result before it is live, unless they use `--hold`.

### e) Switching it off; the stage folder

- `--no-rebase` refuses every moved file, as before (`🟦️.ts:73`). Exit code 2. There is no switch in the environment or the policy.
- A merge does **not** change the stage folder: it is only read. The merged text exists in memory, in the overlay and, after the landing, on live. After a landing with a merge the stage's `tree` therefore differs from live.

## Left for later

- The merged files are not marked in `landings.md`.
- A general sweep of leftover processes (see [2 land-stop](2-land-stop.md)).

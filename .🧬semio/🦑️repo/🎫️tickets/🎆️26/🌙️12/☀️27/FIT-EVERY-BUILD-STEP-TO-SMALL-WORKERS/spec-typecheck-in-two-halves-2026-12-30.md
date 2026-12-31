# ✌️ Type check of a stage in two halves

Confirmed by the main session, 30 December 2026. Not built yet. Reason and figures: `design-import-knot-typical-changes-2026-12-30.md`, third version.

## First half: a switch of `repo stage typecheck`

1. Without the switch the command stays exactly as it is.
2. With it, only the changed scripts are checked. The first line and the result say, in English and German: "changed files only, N importers NOT checked". N is counted, not estimated; when the search ends at its limit of 400, it says "at least 400".
3. The JSON result has a status of its own, neither `passed` nor `failed`.
4. Exit code: one of its own for "no error found in this half", never 0. Errors found give 1, as always.
5. No receipt of a half is ever accepted by the landing gate or reused as a full verdict. A test for exactly that: a stored half, then the gate and the full command on the same stage, and both check everything again.

## Second half: the importers of several stages together

1. Takes several stages (landed ones too, from the list "types owed") and checks their importers together, each file once, against live.
2. Says for each error which stage it belongs to: the stage whose changed file the importer reaches. When several stages reach it, it names all of them and does not guess.
3. Compares with live without the stages (or the known list of reds), so that old errors are not blamed on a stage.
4. Files beyond the limit of importers are named as not checked.
5. Runs as one job on the one large machine.

## Tests first

- Switch off: output, JSON and exit code byte for byte as before.
- Switch on: no error, an error in a changed file, an error only in an importer (the half must not find it and must say that it did not look), nothing changed.
- Gate and cache refuse the half (point 5).
- Two stages with one common importer: checked once, the error assigned to the right one, and to both when both reach it.

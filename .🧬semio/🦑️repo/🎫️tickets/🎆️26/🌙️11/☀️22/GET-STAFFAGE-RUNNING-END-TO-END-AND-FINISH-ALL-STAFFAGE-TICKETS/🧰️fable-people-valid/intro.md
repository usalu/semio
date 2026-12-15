# Lane fable-people-valid: validity of the human assets

Scope: the validity issues the human assets in `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/` already had before lane fable-people-poses converted their pose drawings: open load paths and floating parts, parts and gaps that do not print at the ends of their scale range, skeleton parts outside the body, views that disagree, thermal regions off their declared area. No rule, tolerance or test assertion was changed; every fix is in the asset document.

## How the work was done

1. Every human asset was validated as it stood (`r3-validate.ts --file <asset> --volumes`, two workers, one capacity grant of 1000 MB each). All issues are listed at the end of this report. `classify.py` compared them with the files before lane fable-people-poses: none was introduced by that lane.
2. Each invalid asset got a candidate beside the catalog (scratch), built in this order:
   - a hand-authored edit of the geometry where geometry was wrong (`🧰️fable-people-valid/assets/<id>.py`, one file per asset, idempotent, text-span preserving through `edit.py`, so nothing else in the document moves). The docstring of each file says what was wrong and what the part is now;
   - `pens.ts` of lane fable-people-poses for filled parts below 0.2 mm on paper at an end of their range (the outline takes the pen that is missing);
   - `joins.ts` for pairs of outlines closer than 0.15 mm (both outlines take half the gap, the ink joins), written into the decision `thinElements` by `note_pens.py`.
3. Each candidate was proven inside a capacity grant (`fix.sh`): whole-asset validation with every measured volume rule, the check CLI on the file, and the silhouette guard of the default pose against the catalog file (`silhouette.ts`: every row SAME or BETTER, none WORSE).
4. A proven candidate was landed by `land.sh`: `repo claim add` on the file, digest of the catalog file compared with the digest the candidate was built from (a file another lane changed meanwhile is not overwritten, the candidate is rebuilt), write, `repo claim release --fixed`.

Tools kept in `🧰️fable-people-valid/`: `validate.sh`, `fix.sh`, `land.sh`, `apply.py`, `edit.py`, `parts.py`, `joins.ts`, `apply_pens.py`, `note_pens.py`, `silhouette.ts`, `probe.ts`, `outside.ts`, `profile.ts`, `connected.ts`, `gaps.ts`, `extents.ts`, `triangles.ts`, `thermal.ts`, `shapes.py`, `classify.py`, `issues.py`, `report.py`, the hand edits in `assets/` and the landing log `landed.txt`.

## Evidence commands

```sh
source .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️fable-people-valid/env.sh
# whole-asset validation of one person as it stands in the catalog (VALID on the last line)
repo capacity run --memory=1000 --language=en -- zsh -c "cd '$R3' && '$B' r3-validate.ts --file '$C/👤️humans/<id>/🔣️.json' --volumes"
# check CLI (✓ is clean)
repo capacity run --memory=1500 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset <id>
# candidate, proof and landing of a list of people (two workers, one grant each)
zsh "$K/fix.sh" <id>… && zsh "$K/land.sh" <id>…
```

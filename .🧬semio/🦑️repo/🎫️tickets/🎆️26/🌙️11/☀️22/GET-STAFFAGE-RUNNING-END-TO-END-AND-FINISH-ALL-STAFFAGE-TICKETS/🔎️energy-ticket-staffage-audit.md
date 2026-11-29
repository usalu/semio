# Energy ticket staffage audit

Ticket audited: `🎆️26/🌙️11/☀️13/APPLY-REVIEW-FEEDBACK-TO-ENERGY-VIDEOS-AND-RENDER-FINALS` (status `open`, last interaction a reopen at `🎫️ticket.json:332`, no close after it).

## 1. Occurrences of "staffage" in the energy ticket

| Location | Role |
| --- | --- |
| `🎫️ticket.json:116` | File path in the close interaction (`ticket.close`, 2026-11-14 12:46): test module `🧪️tests⚙️🔣️staffageonly`. Name only. |
| `🎫️ticket.json:128` | File path in the same list: `🧪️tests💻🐍️mediastaffage`. Name only. |
| `🎫️ticket.json:155` | File path in the same list: `🧪️tests💻🐍️staffageonly`. Name only. |
| `CONVENTIONS.md:123-126` | Notation rule: staffage and devices only via handcrafted casts (`fitted_staffage`, `staffage_motion`); test `🏗️authoring/🎨️visuals/🧪️tests/🐍️staffage_only` must stay green. |
| `BRIEF.md:75-76` | Same rule as CONVENTIONS, stated in the brief. |
| `RENDER-PIPELINE.md:74` | Points to the other ticket `☀️01/HANDCRAFTED-STAFFAGE-IN-ARCHITECTURE-COURSE-CLIPS` as the course deliverable. Reference only. |
| `RENDER-PIPELINE.md:132` | Lists the energy visuals/staffage test entries in the `script.ts` test list (`:118-121`). Reference only. |
| `UI-INTRO-REPORT.md:36` | Out-of-scope dependency note: `🎨️visuals/🧍️staffage/🐍️.py` is needed to run anything (digest label for dependencies outside the cast root). Not a change. |

The word does not occur in `FEEDBACK.md`, `MAPPING.md`, `SUMMARY.md` or `VERIFICATION.md`.

## 2. Does any acceptance or open item require staffage work?

No.

- The ticket description and the feedback items F00-F29 (`FEEDBACK.md`) cover units notation, references, DIN 4108-6 symbols, roadmap placement, ventilation/cooling/heating scene corrections, and real-frame UI intro. None mentions staffage assets, the staffage catalog, or the staffage website (`🎓️teaching/🏛️architecture/🧍️staffage`).
- The only staffage-related work item is the rule in `CONVENTIONS.md:123-126` and `BRIEF.md:75-76` that the staffage test must stay green. That is a constraint on the energy sources, not a staffage asset change.
- `UI-INTRO-REPORT.md:36` names a staffage file as an out-of-scope dependency only.

## 3. Open items, as written

From `SUMMARY.md:47-49` (`## Not done`):

- "The voice track is silent: there is no speech key (`🎓️teaching/.env` is missing) and no cached audio."
- "English finals are not rendered."

From the top-level `summary` field of `🎫️ticket.json`:

- "Not done: voice track silent (no speech key), English finals, shared-code refactorings listed in SUMMARY.md."

The refactorings are listed at `SUMMARY.md:51-62`. `SUMMARY.md:51-53` says they are "outside the feedback" and "not part of this ticket", which conflicts with the ticket summary field.

Ticket state: the ticket is still `open`. Round 5 changed the heating F27 equation (`VERIFICATION.md:50`, `:67`, `:39`), and the reopen at `🎫️ticket.json:332` asked for that simplification, but no close follows it. The ticket is therefore not closed after its last change.

## Open tickets scan

- Scanned: 3625 `ticket.json` files. 416 have `"status": "open"`. Three files do not parse (`🎆️26/🌙️08/☀️01/TOTAL-JSON-PURGE`, `🎆️26/🌙️05/☀️30/PLAYGROUND-STATIC-IFRAME-SITES`, `🎆️26/🌙️05/☀️25/FIX-OUTDATED-NX-DEV-CONFIGS`). None of them matches the staffage grep.
- `grep -rli staffage` over all ticket.json files hits 35 tickets. Of these, 23 have "staffage" in the title or slug. All 23 are `closed`.
- Open tickets whose ticket.json contains "staffage": one, `APPLY-REVIEW-FEEDBACK-TO-ENERGY-VIDEOS-AND-RENDER-FINALS`. The match is only the test-module file names in section 1, so the ticket is not about staffage.
- Open tickets whose title or slug contains STAFFAGE: none.

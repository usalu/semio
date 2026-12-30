# 🗺️ PDF editor: production plan and shared brief (2026-12-23, 21:15)

Read this first. `T` = this ticket folder. `R` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`.

## State
- Landed at 21:10 with `LANDING-ALL/land.py`: steps 1 to 22. None of their Rust has been compiled. `land.py revert` undoes only the last group.
- Landed: `warden-double-claim.patch` (the old warden ended with the 20:22 reboot).
- Open: steps 23 to 36. Nothing is served; the landing freeze is over.
- The last browser runs (`🗑️generated/journey-fixed`, `served-journey`) used the code before the landing.

## Lanes (one owner per file set)
| Lane | Owns | Goal |
| --- | --- | --- |
| compile | the cargo gate, all Rust compile errors and Rust test failures of landed steps | A, B, D, P, W of `LANDING-ALL.md` pass; then describe, browser facet and launch |
| host | TypeScript under `🧰️framework`, steps 23 to 36 | type check and suites pass; 23 to 31 ready and landed after the first launch; lock files |
| journeys | `pdf-pane-journey.ts`, `journey-kit.ts`, `sweep-*.ts`, product causes of failing journeys | every check verifies a result, and passes in the served app |
| features | `R/✏️editor` (native-save append, export), except files the compile lane is fixing | page appending, PNG export progress and cancel, gaps found by the audits |

## Rules
- One cargo on this 16 GB machine. Every Rust command goes through `sh "$T/cargo-gate.sh" <name> …`; never call cargo directly, never queue more than one run per lane, no retry loops. Only the compile lane runs broad builds. Other lanes queue one filtered run with `CARGO_GATE_PRIORITY=7`.
- `repo` commands need `export SEMIO_MACHINE_STATE_DIRECTORY="$HOME/Library/Caches/semio/state/3f08bbea" SEMIO_LANGUAGE=en`.
- No git command that changes the repository or the tree, no worktrees. Other people edit the same tree: re-read a file before editing, never revert edits that are not yours.
- Follow `CLAUDE.md`: no comments inside definitions, no compatibility layers, English and German for every text, a language-agnostic fixture per feature, checked against a third-party library.
- Output goes to `🗑️generated`; findings go into one markdown file per lane in `T`, updated as you go. State what was run, what was read and what is unproven.
- Processes: stop only what you started yourself.
- A change to a Rust source during a describe or launch makes the build stale. The compile lane announces both in `T/🗑️generated/BUILD-HOLD`; while that file exists, write Rust changes as patches.

## Added 21:30 after the two audits
| Lane | Owns |
| --- | --- |
| hardening (agent) | `🔨️modules/🔗️xref`, `🗜️filters`, `⬇️lift`, `🚪️io/📤️export/🪡️graft`: findings of `AUDIT-ROBUSTNESS-2026-12-23.md` except 8 |
| pdf-text-selection (agent) | gap 1 of `AUDIT-FEATURES-2026-12-23.md` |
| pdf-signatures (agent) | gap 2 |
| pdf-page-tools (agent) | gaps 3, 5, 6, 12, 13, 14, 15 |
| pdf-features | its first list, audit finding 8, then gaps 9, 8, 7 |

Not assigned: gap 4 (OCR) and gap 10 (comparison). OCR needs a recognition model, which conflicts with the rule against external runtime libraries. Gap 11: PNG progress is with pdf-features; printing in the wgpu shell is open.

Agents run inside the coordinator's session and cannot be messaged by name: leave notes for them in their report file (`TEXT-SELECTION-`, `SIGNATURES-`, `PAGE-TOOLS-`, `HARDENING-2026-12-23.md`).

21:35: `land22-pdf` ended with exit 0: every library of the PDF workspace compiles with steps 1 to 22.

## Patch stack for the second build (21:35)
Order: landing steps 23 to 31 (with `land.py`), then `hardening.patch`, `reference-translation.patch` (in work), `FEATURE-PATCHES/1` to `6`, `PAGE-TOOLS-PATCH/page-tools.patch`, `PAGE-TOOLS-PATCH/page-spread.patch`, text selection, signatures. A later patch is written against the tree plus every earlier patch, not against the bare tree. Check with
```sh
python3 "$T/stack-patches.py" "$PWD" <empty scratch folder> "$T/hardening.patch" "$T"/FEATURE-PATCHES/*.patch "$T/PAGE-TOOLS-PATCH/page-tools.patch" <next patch>
```
It copies only the touched files, applies in order, and lists failures and files that several patches change. The scratch folder is emptied first: name a new one. The coordinator lands the stack after the first served build and the first full journey run.
State 21:35: hardening (revised) and features 1 to 6 stack. 21:40: steps 23 to 31 and everything up to `page-spread` stack; 21:48: `page-spread` final (explicit `PageSheet`), `reference-translation.patch` in the stack with one small change open, text selection being rebased.

Open from hardening, to check in the served app: thin lines of an A0 scan in the sampled preview (nearest sampling can drop hairlines; a reduction that keeps dark pixels would not), and its repaint time.

22:21: `land-batch.py` replaces the manual order: it holds the 20 patches in sequence, checks on a copy, lands with a backup and refuses while `BUILD-HOLD` exists. All 163 changed Rust files parse (syntax only). Signatures are not in it.

# 🧾️ Editor and viewer: state on 24 December 2026

**Nothing has been compiled or tested in Rust.** Every statement below describes source, not behaviour.

## Commands run

| Command | Result |
|---|---|
| `sh one-cargo.sh repo cargo --store=shared --configuration=prototype --parallelism=3 -- check -p semio-s-artifact-trinity-rewriting-editor …` | stopped on the coordinator's request while waiting for the lock; no output |
| `python3 -I` expression oracle of an interim parser | 8/8 agreed; parser and oracle were removed when the expression crate replaced them |
| `sh editor/build.sh` | never queued: the schema crates had not been built |

## Built

All paths are below `♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any`.

| Part | Where |
|---|---|
| Left and right canvas views with role marks and one position per variable | `👁️viewer/🔭️rule-views` |
| Readable rule text | `👁️viewer/📝️rule-text` |
| English and German sentences | `👁️viewer/🗨️messages` |
| Gestures as mutations | `✏️editor/✋️rule-gestures`, `🎮️commands/🧾️rule-edits`, `🎮️commands/🕸️node-graph-edit` |
| Preview session, instance owner, run and job | `✏️editor/🏃️preview` |
| Apply, and rule from selection | `✏️editor/🏁️apply`, `🎮️commands/👁️preview-controls` |
| Canvases, outcome words, miss reasons, warnings | `✏️editor/🧱️canvases`, `🚦️outcome` |
| Expression drafts, highlighting, completion, error position | `✏️editor/🧮️expression-editor` |
| Parameters and strategy, catalogue with examples, inspector | `✏️editor/🎭️modes/…/🎛️parameters`, `📌️panels` |
| Viewer: two drawn rule canvases and the text | `👁️viewer` |

Labels and keys: `labels.md`. Build script: `build.sh`, run as `sh one-cargo.sh sh editor/build.sh` from the repository root.

## Tests written, none run

Rule views, gestures, preview session (growing, oscillating, supersession, unchanged input, cancel, turn time at 1,000 and 10,000 nodes), run start and restart after edit, undo, redo and remote edit, apply and inverse, canvases, expression drafts, rule text, app laws in `✏️editor/🧪️tests`, viewer.

No turn time has been measured. No third-party oracle of my own covers the editor.

## Expected to fail or need work at the first build

- Written against interfaces not compiled: the engine (`explanation`, `warnings`, new codes and outcomes), the expression crate, and framework UI, job and tool run types. Expect type errors.
- `compile_rule` (owned by the schema session since 23 December) did not yet set `Strategy.times`, `PatternPort.any` and `.free`, or `ForbiddenPattern.condition` when last read, so that crate may not build.
- The inferences crate exports `parse_condition` and `parse_expression`; I saw no such functions in `▶️rule-application`.
- `🧬️schema/🧪️tests/🔬️rule-application` expects the Jack grammar and a `binary` helper.

## Gaps against the request

- Not started: the second wave (`second-wave.md`): `newKind` on the right canvas, forbidden groups with conditions, `any` and `free` ports, `times`, `selected` in `rule:out`, the working graph's `Domain`. `Outcome::Completed` and the `unknown-property` warning are worded; the record fields had not landed.
- Undirected ports are kept when creating a rule from a selection (second-wave point 4), untested.
- Text and typed number parameters preview on commit, not while typing. Number steppers preview while dragged.
- The inspector uses text fields for name and kind, not a list of the manifest's kinds.
- The viewer has no live preview.
- `graph:out` computes within a fixed fuel of 2,000,000 units in one call; it is bounded but can take longer than a frame.
- Apply builds its leaves in one turn, linear in the number of effects.
- The preview copies the working graph once per graph change inside the poll; unmeasured.
- Rule text is highlighted with the Jack lexer.
- Old TypeScript twins of the windows were not updated, except one outdated comment.

## Changes outside the editor and viewer folders

Before the schema session took them over, I edited `🔨️modules/▶️rule-application` (the handover in `engine-interface.md` assigned it to the editor), added the expression crate dependency to the inferences `Cargo.toml`, and removed the old `🧬️schema/🧪️tests/🔬️rule-application` once; the schema session has since written its own.

# Lane gaps (24 December, 18:25). Rust: written, not compiled
`S` = the Forms `✳️any` subset, `E` = `S/✏️editor`, `F` = `🧰️framework`, `OS` = `F/🛍️products/💻️os/🔨️modules`, `R` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements`, `UI` = `F/🔨️modules/🖱️ui`.

## Two lines left in files held by the review agent
- `E/🧵️retained-commands`, after the command `match`: for `AddQuestion | AddStep | DropQuestionKind` call `add_question::localize_seeds(&mut emit.artifact_mutations, view.locale == Locale::De)`. Until then seeds stay English.
- `E/🕹️play-app` (second `builder::render`): call `builder::render_with_peers(…, interaction.peers)`. Until then the builder shows no peers (the viewer already does).

## Per item
1, 2, 4, 5, 8, 10 done (as reported before). 3: layout names localized; seeds and new page titles ready (`localized_seed`), waiting for line 1.
6 done: Try keeps the questions as first seen (64 KiB, above that only answered ones) and `answer_drift` reports removed, changed and added; an answer hidden by one's own answers is no drift. `answering` draft code removed.
7 done: `app_commands!` rows may be `@retained`; `setTryValues` and `resetTry` have no `handle`.
9 done in source except line 2: framework interaction presence, no new presence type. Viewer names who is there; builder badges the questions others selected.

## Framework files (sync into the frozen copy)
Needed to compile and run Forms (`copy-files.txt` names only the block-list `🦀️.rs`):
- `OS/🔌️plugin/📣️macros/📜️wp2-declaration/🦀️.rs` (`@retained`; without it the editor does not compile)
- `UI/🎬️scene/🧬️schema/🧩️block-list/` `🦀️.rs`, `🟦️.ts`, `🔣️.json` (`clipboard`; an old `🦀️.rs` rejects the builder scene)
- `R/🧩️BlockListHost/🟦️.tsx`, `UI/🧱️elements/🌳️Tree/⚡️actions/🟦️.tsx`, `R/🗣️Interpreter/✍️input-views/🟦️.tsx`
- tests: `UI/🧱️elements/📝️Field/🧪️tests/♿️control-state/🟦️.tsx`, `OS/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️block-list-interaction/🟦️.tsx`

## SEPARATE STEP: NamedLayout labels (can be left out of the first site build)
To leave it out, give `E/🎭️modes/✍️fill` and `📨️responses` their plain string names back in the copy (they are synced with the plugin).
- `UI/📜️declaration/📐️layout/`: `🧭️layout-contract/🏷️named-layout/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml` (NEW dependency `semio-ui-locale`: refresh the Cargo.lock files)
- Rust: wgpu `R/🐚️Shell/…/📥️staging/⚓️dock/` (3 files), schema `📽️projection/🎟️rows-h-t`, tests in manifest, UI, Shell (3) and Dock
- TS: `F/🔨️modules/🛂️manifest` (contract types, generated manifest), `F/🔨️modules/🖥️platform`, `R/📌️ChromePanels` (2), `R/🏛️ShellHost/📐️layout-hotkeys/🟠️handle-template-drop`
- Plugins: remodel (2), flow, generation2d, generation3d, lowpoly, norm (manifest-and-media, handcrafted-workspace). Component descriptors with `namedLayouts` need `describe` again.

## Ran
- vitest: `♿️control-state` 10/10, spawned-program-session 59/59. `app-mode-layouts` does not load (missing `🪪️shell-session`, not from this lane).
- bun: block-list 20/20, ChromePanels 21/21, report 6/6, answering 6/6, drift+responses 2/2, seeds+window config 2/2.
- Failing in others' model work: schemas 2, consumers 1, sqlite 7, templates 1.
- No cargo, no `tsc`, no browser.

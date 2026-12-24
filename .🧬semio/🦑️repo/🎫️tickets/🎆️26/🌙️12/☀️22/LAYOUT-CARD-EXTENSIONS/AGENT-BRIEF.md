# 🧭 Layout production readiness: shared brief

## Paths
- `T` = this ticket folder. `L` = `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout`. `A` = `L/🏅️standards/🔖️1/🪆️subsets/✳️any`. `E` = `A/✏️editor`. `ENG` = `E/⚙️engine`. `IO` = `A/🚪️io`.
- Quote emoji paths in single quotes.

## Rules
- Live shared worktree: re-read each file right before editing, make small targeted edits, never run a git command that changes anything, no worktrees.
- Follow `CLAUDE.md`: no edits to `AGENTS.md`, no legacy or compatibility code, concise code, no comments inside definitions, docstrings start with an emoji, UI text in English and German with no default language, failing test first, no external runtime libraries.
- Edit only your own area. If you need a change elsewhere, message `main` with the exact change and carry on.
- Temporary output only in `T/🗑️generated` or the session scratchpad.
- Never use IDEs or `repo dashboard`. Dev servers belong to the `app` lane only.
- Delete nothing you cannot prove unused, and nothing changed in the last 48 hours.

## Building
This Mac has 16 GB and many lanes, so memory is the bottleneck.
- At most one build per agent, always through the queue: `repo --language=en cargo --store=shared --configuration=prototype -- <check|test> --manifest-path '<L>/Cargo.toml' -p <crate>`. Use the smallest crate, and `check` before `test`.
- TypeScript: `repo --language=en test-file <path>` and `repo --language=en typecheck <path>`.
- Cards without cargo: `T/card-tests.sh`, `T/card-host-tests.sh`.
- Waiting for capacity is normal. Build in the background and keep writing.
- An error outside your area is probably another lane mid-edit: note it, continue, retry later.

## Owners
| Lane | Area |
|---|---|
| schema | `A/🧬️schema`, `IO/📝️text/🧬️mutations`, `IO/💾️binary/🧬️mutations` |
| inspector | `E/🎮️commands/{🩹️patch-frame,🧵️patch-page,📄️patch-document,📥️canvas-drop,🚫️faults}`, `E/📌️panels/🔍️inspection` |
| card host | `ENG/🃏️card-host`, `ENG/🎬️scene/🃏️cards`, `ENG/🖼️render-work`, `L/🔨️modules/🃏️card` except `🧩️extensions/🔷️shape`, `E/📌️panels/🚦️preflight` |
| text and thumbnails | `ENG/🎬️scene` except `🃏️cards`, `E/📌️panels/🛍️catalogue`, pages panel, `A/👁️viewer` |
| export | `E/📤️export-tool-job`, `ENG/📤️export`, `E/🎮️commands/*export*`, `IO/📤️export/🃏️card-scene`, `IO/🔀️interchange/📕️pdf/🦀️.rs`, `IO/🔀️interchange/📐️step/🧵️export/🦀️.rs` |
| arrange | new arrange, page and zoom commands, `E/🎭️modes/✏️edit/🪟️windows/🔭️zoom` |
| canvas interaction | `E/🎮️commands/{👇️canvas-pointer-down,↔️canvas-pointer-move,👆️canvas-pointer-up,🧭️gumball}`, `E/🖼️canvas`, `E/🎭️modes/✏️edit/🛠️tools`, `E/🎭️modes/✏️edit/🪟️windows/📐️blueprint`, `E/🫧️transient` |
| import and dead code | `E/🎮️commands/📂️import-file`, `E/🎞️reserved-import-job`, `E/📂️image-picker`, `E/📋️clipboard`, `L/🔎️original-body`, `L/Cargo.toml` |
| other session | the rest of `IO` |
| shapes | `L/🔨️modules/🃏️card/🧩️extensions/🔷️shape` |
| examples | `L/📚️examples`, `E/📚️examples`, `A/🖼️assets` |
| hub | `🌎️hub/🧩️compositions/📏️layout`, `E/👥️presence` |

Shared by all, small edits only: `E/🧱️create-layout-app/🦀️.rs`, `E/🦀️.rs`, `E/🎮️commands/🦀️.rs`, `E/🗣️terminology`.

## Report
Only what you ran: files changed, tests with exact pass and fail counts, what is not verified. Write it to your own markdown file in `T` and return at most 400 words.

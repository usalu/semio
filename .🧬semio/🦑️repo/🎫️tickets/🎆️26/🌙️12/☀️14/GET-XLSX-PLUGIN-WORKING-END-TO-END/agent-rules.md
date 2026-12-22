# Rules for agents of this ticket (2026-12-22)

- Obey the repo's CLAUDE.md. No git command that modifies anything, no `AGENTS.md` edits, no comments inside definitions, concise long-term code, tests first with language-neutral fixtures and an independent oracle, texts in en and de. Others edit the shared tree at the same time. The ticket is open; do not open or close tickets.
- `T` = this folder, `X` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx`, `B` = `X/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`, `Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`.
- **Effective source.** Restored features wait in the stage `Z/stage-full` (51 files: number formats, viewer display, formula chains, bulk paste, localized clipboard). Read a file from `Z/stage-full/tree/<path>` when it exists there, otherwise from the live tree. Never edit `stage-full`, `stage` or the live tree.
- **Own stage.** Write changes only to your own stage folder, made with `repo land checkout <stage> <path>`. When you change a file that `stage-full` also holds, start from the `stage-full` copy and list that file in your report, so the coordinator can merge.
- **No compiling.** No Cargo, no wasm or graph build: memory (16 GiB) is reserved for the coordinator's test build. One light check at a time: `repo tools exec --light bun -- test <path>`, `.venv/bin/python -I`, `rustfmt --check`. Because nothing is compiled, check every type, signature, enum match and trait method you use against its definition.
- Kill no processes, delete no caches. `🗑️generated` of ticket 26/11/20 COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR holds the only copies of lost work: read it, never change it.
- Read `lost-work-audit.md`, `bulk-paste.md`, `number-formats.md`, `dependency-chain.md` and `dynamic-array-undo.md` in T before proposing work, so nothing is done twice. Older notes describe older trees: verify against the source.
- Separate what you verified from what you infer. Report briefly; details go to your markdown file in T.

## Building feature slices

- Read `feature-audit.md` for evidence, dependencies and lanes. Build one slice completely: schema, command, mutation, inverse, view, en/de labels, keyboard, accessible names, laws, fixtures with an independent oracle. No stubs, placeholders or half-connected controls.
- Put behaviour in new files. Shared registration files (editor root, command enum, mutation enum and its JSON, proto, GraphQL, TypeScript and text mirrors, manifests, locks, oracle lists) are merged by the coordinator: do not stage them. Give the exact lines in a file `registration.md` in your stage root, per target file with the anchor text before and after.
- One undo step per user gesture. Multi-user: every mutation carries the revision checks and conflict targets its neighbours carry. Work must scale with the change or the viewport, not the workbook.
- Only the grid lane changes the table renderer or its UI contract.

# 🧭️ Shared brief for every CAD production agent (2026-12-24)

Short names (from the repository root `/Users/ueli/Documents/semio`):
- `T` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END`, reports go to `T/production/`
- `CAD` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad`, `ANY` = `CAD/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `BREP` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`

Rules
- Read `CLAUDE.md` first and follow it. Never edit `AGENTS.md`. No git command that changes the tree. No worktrees.
- The live editor is Rust: `ANY/✏️editor` renders through a wasm guest. The TypeScript engine below `✏️editor/⚙️engine` is a second implementation without users; keep it consistent, spend little on it.
- The machine has 16 GB of memory and one long boot build owns the compiler. Do not start cargo, wasm, bundle, `repo run`, `repo test` or `repo dev` commands unless your task says so. The coordinator compiles.
- Others edit the same tree. Re-read a file right before editing it, keep edits small, never revert foreign changes.
- Quote paths: they contain emojis and variation selectors. Discover paths with `find`; do not type them from memory.
- Report only what you saw. Mark every claim as read, run or assumed. Say plainly what is untested.
- Final message: at most 25 lines, with the report path. Details belong in the report.

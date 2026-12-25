# ✂️ Brief: split one Rust crate below its source boundary

Repository: `/Users/ueli/Documents/semio`. Ticket folder (T): `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SPLIT-OVERSIZED-GIS-BROWSER-CRATES`.
Five crates of the GIS browser build exceed `[package.metadata.semio.rust-source-boundary]` (262144 bytes, 4000 active lines). You split exactly ONE.

## Hard limits
- NEVER write to the live tree. Write only below `T/work/<your crate>/tree/`, mirroring repository paths (`tree/🧰️framework/...`). Copy a live file there before editing it, and record its sha256 in `T/work/<your crate>/bases.txt` as `<sha256>  <repository path>` at copy time (new files: `new  <path>`). Others edit the live tree right now.
- NEVER run cargo, rustc, rustfmt, `repo cargo`, `repo stage`, `repo land`, a build or a test. No git command that changes anything. No worktree. No edits to AGENTS.md. Do not start agents.
- Do not touch the root `Cargo.toml`, any `Cargo.lock` or `📋️build-owners.json`: the coordinator does. Never raise a limit.
- Quote paths (emoji, variation selectors): copy them from `ls`/`find` output, never retype them. Paths stay below 256 characters.
- Avoid tree-wide greps over `.🧬semio`; restrict searches to `🧰️framework`, `✏️s`, `🌎️hub` with `--include`.

## What to deliver
1. ONE cohesive module set moved into a new crate BELOW the old one (the old crate depends on the new one; no cycle, so nothing moved may use anything that stays). Folder and naming follow the sibling crates, e.g. `🎯️targets/🧊️wgpu/🚰️shell-frame-pumps` (split off `shell-actions` with its own `*Ctx`), `🔌️plugin/🎞️media/📦️packages/🦀️rust`. Files: crate root `🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml` (own source boundary: maxSourceBytes 262144, maxSourceFiles 32, maxActiveLines 4000, `[lints] workspace = true`, `workspace = "<relative root>"`), `📦️packages/🦀️rust/📋️project.json` (copy a sibling's shape).
2. Modules are mounted with `#[path]`, so existing files can stay where they are and be mounted by the new root; a file is mounted by exactly one crate afterwards. `use super::*;` in a mounted child keeps working only if the new root imports everything the child used.
3. The new crate root starts with `//!` docs beginning with a unique emoji, then EXPLICIT imports. A crate root beginning with `use super::` is refused by the build. No glob of the old crate (that would be a cycle).
4. Declare every dependency the moved code uses, with the same target tables, features and renames (`package = ...`), relative paths recomputed. Remove from the old manifest only dependencies you proved unused there (including its tests); when unsure keep them.
5. The old crate re-exports with an explicit list or `pub use new_crate::*` so every external caller compiles unchanged. Visibility: anything the old crate uses across the new border must become `pub` (`pub(super)`, `pub(crate)` and private fields/methods do not cross). Check fields, constructors, methods, consts, macros and statics.
6. Inherent `impl` blocks may only be in the crate that defines the type, and trait impls obey the orphan rule. In the shell crates the `*Ctx` structs are borrowed splits of `ShellState`: moved methods get their own `<Name>Ctx` with the same fields plus the `as_<crate>()` bridges they need, and the old Ctx gets `as_<new>()`. Calls inside the old crate become `self.as_<new>().method()`. A moved method that callers OUTSIDE the old crate invoke on the old Ctx keeps a thin delegate there, so callers stay unchanged. Find those callers by grep.
7. Target: old crate at most about 90% of each limit (<= 235000 bytes AND <= 3600 active lines), new crate also below 90%. Choose the cut by cohesion and few border crossings, not by size alone.
8. Tests: `#[cfg(test)]` modules and test crates that mount or `super::*` into moved code must still resolve. A crate feature such as `testkit` that the moved code needs must exist on the new crate and be forwarded by the old crate's feature. Move test-only dependencies along.
9. Repository rules: concise code, no comments inside definitions, docstrings start with a unique fitting emoji, no compatibility layers, no macros to hide the move.
10. Tests or tools that read source by path or mention the owning crate of a moved file (search for the file names and the old crate name in `*.ts`, `*.rs`, `*.json`): update them in your tree when the split makes them wrong.

## Check before you report (nothing is compiled, so this is the only check)
- For every moved module list each identifier it uses that is not defined in it, and show it is imported in the new root or the file. Do the same for the old crate's remaining uses of moved items. Write a small script if it helps (keep it in your work folder).
- Measure both crates with the build's own counter (stage paths override the live tree):
  `cd /Users/ueli/Documents/semio && /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun "$T/measure.ts" --stage="$T/work/<your crate>/tree" --only=<old name>,<new name>`
  It prints wasm32/host with no and all features; every row must be `ok`. It also fails when a `#[path]` target is missing.

## Report (write `T/work/<your crate>/notes.md`, max 60 lines, and repeat the essentials in your final message)
What moved and why this seam; new crate name and folder; before and after numbers; every visibility change; delegates; external callers checked; files written; and plainly what you could NOT verify or are unsure about. Do not claim it compiles.

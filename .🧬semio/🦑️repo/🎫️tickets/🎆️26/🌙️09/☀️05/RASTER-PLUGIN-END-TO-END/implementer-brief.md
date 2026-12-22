# Brief for raster implementers

Repo root `/Users/ueli/Documents/semio`. Read `CLAUDE.md` first; it applies in full.
`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`.
Ticket folder = the folder of this file. Audits there: `raster-feature-audit-2026-12-22.md`, `raster-reliability-audit-2026-12-22.md`. They came from reading only and contain mistakes: confirm the problem in source before changing anything, and say so if it is not real.

## Shared worktree
- Other agents and machines edit the same files, and saved files replicate within a second. Edit only the files your task names or clearly needs. Make small exact edits; re-read a file right before editing it; never overwrite a file wholesale that you did not create.
- Never use a git command that changes the repository or the worktree. Reading with `git show`, `git diff` and `git log` is fine.
- If a file you expect is missing, do not recreate it: report it. It may still be arriving from another machine.
- Never edit `AGENTS.md`. Never print or touch `--help` and `--help.pub` in the repository root.

## Builds
- Do not run cargo, rustc, `repo cargo`, `repo test-rust` or the playground. The coordinator owns all builds because the machine has memory for one. Since you cannot compile, check every name, path, trait import and signature you use against its definition.
- You may run single TypeScript test files with the Bun under `~/Library/Caches/semio/runtimes/bun/*/bun test ./<path>`.
- Admission refuses a crate above 262,144 source bytes, 32 files or 4,000 active lines (`#[cfg(test)]` files are free). `raster-model` is about 234 KB and `editor-commands` about 244 KB, so substantial new code needs its own module in a smaller crate or a new crate registered like `🧬️schema/🎯️selection/📦️packages/🦀️rust`.
- A crate that derives `ArtifactSchema` needs `semio-framework-schema-state` and `semio-framework-schema-composition`.

## Code
- No comments inside definitions. Docstrings start with a fitting emoji. No compatibility, deprecation or migration code. No new runtime libraries.
- Schema first: keep the Rust, TypeScript, JSON, GraphQL and proto leaves of a changed schema in step.
- User-visible text in English and German. Expensive work is chunked, cancellable and shows progress, following the neighbouring commands.
- Every feature gets a language-neutral JSON fixture that a Rust test reads, plus a TypeScript test that checks the same fixture against a third-party library already in the repo (`sharp` for pixels). Include undo.

## Finish
Write `<ticket>/notes-<your-topic>-2026-12-22.md`: what was confirmed, what changed file by file, what is untested. Final message: files changed, tests run with real results, and what the coordinator must compile or run.

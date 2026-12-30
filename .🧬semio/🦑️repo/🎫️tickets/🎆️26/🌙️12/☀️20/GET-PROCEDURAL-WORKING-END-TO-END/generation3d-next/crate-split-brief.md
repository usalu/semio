# ✂️ Splitting one over-limit 3D brep crate (brief for one agent)

Repo root: /Users/ueli/Documents/semio. The source admission refuses a crate with more than 4000 active lines (library module closure without tests). The limit stays. Count with `python3 "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation3d-next/count-crate-lines.py"` (raw lines, matched admission within 0.3 % on brep-boolean; prints the largest crates).

## Goal
Split your crate along its own seam into two crates (more only if two cannot fit), each at 3200 lines or less, with room for what the pending patch stacks add to it. All public paths of the existing crate stay the same through re-exports, so no user changes. The existing package stays the facade on top; the new package `<existing>-<seam name>` sits below it (no dependency cycle).

## Worked example, done today
🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean: new lower crate in `🧵️stitch/` (🦀️.rs as lib root, `📦️packages/🦀️rust/Cargo.toml`), module folders moved into it, `pub(super)`/`pub(crate)` became `pub` there, the upper lib root declares `use lower::module;` so that `super::module::Item` paths keep working. The script used (imports rebuilt from actual usage) is /private/tmp/claude-501/s/570836594161/scratchpad/split.py; read it for the method, do not run it.

## Rules
- Live tree, shared with other machines and agents. Edit only your crate's folder (including the new one). NOT 🧰️framework/Cargo.toml, NOT any lock file, NOT any .patch file, NOT another crate. Hand the manifest lines back to me.
- No git command that changes anything. No cargo, no builds, no wasm. No recursive or wildcard deletion; remove single files with os.remove and empty folders with os.rmdir.
- No comments inside definitions; docstrings start with a unique emoji. No compatibility layers. Every new path under 256 characters. Folder names follow the existing emoji taxonomy.
- Back up your crate folder first into your own new subfolder of /private/tmp/claude-501/s/570836594161/scratchpad.
- Watch for: sources that two crates compile (`#[path]` or `[lib] path` pointing into your folder from another Cargo.toml); tests that include moved files (`#[path]`, `include_str!`, `include!`, TypeScript imports, any file naming the old paths, search the whole tree without node_modules/.cache); `testkit` or other features; macros exported or used (`macro_rules`, derives, `semio_framework_value::artifact_retire_*`); inherent impls and trait impls must live in the crate of their type or trait (orphan rule); items only used by tests that become visible across crates (`#[cfg(test)]` items of the lower crate are invisible to upper tests); `pub use` of everything that was public; trait imports that are only used by method calls; unit-test packages that are separate crates.
- Verify: parse both lib roots with the pinned rustfmt, run from inside 🧰️framework: `rustfmt --edition 2021 --emit stdout <lib root> >/dev/null` (it follows modules). Then check statically that every name used in each crate is imported or defined there, that every item used across the boundary is `pub` (methods and fields too), and that each Cargo.toml lists exactly the crates its sources and tests name.
- Read which pending patches touch your crate (stack lists in apply-b.sh and apply-c.sh next to this file, patches in this folder, ../generation2d-next and ../flow-extensions-next): leave room for their additions, and prefer a seam that keeps their hunks in few files.

## Report back (short)
1. New package name and folder, the workspace member line and the `[workspace.dependencies.…]` block for 🧰️framework/Cargo.toml.
2. Line counts of both parts, now and estimated after stacks B and C.
3. Every changed, moved, added, removed path.
4. For the patch rebase: the list of pending patches that touch moved files or a changed lib root, the old→new path map, and anything a rebaser must know (for example added `#[cfg(test)]` on items that are now public in the lower crate).
5. What you could not check statically.

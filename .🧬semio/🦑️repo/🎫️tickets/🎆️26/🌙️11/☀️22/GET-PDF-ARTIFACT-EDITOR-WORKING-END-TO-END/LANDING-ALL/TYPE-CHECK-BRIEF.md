# 🔎️ Brief: find compile errors by reading, before a compile round is spent

Goal: every place that would stop the Rust build (and TypeScript typecheck) of the patched tree is found without cargo.

## Rules
- Never write to the live tree (`🧰️framework`, `✏️s`, `🌎️hub`, everything outside the ticket folder). A build reads it. No git command that changes anything.
- Never write through a symlink. `node_modules` anywhere is a link to a shared cache: no chmod, no write, no delete there, ever.
- No cargo, no compile, no `repo` build or test, no tsc. Allowed for syntax only, one process at a time: `~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc -Zparse-crate-root-only --edition 2021 <file>` on files in your copy (it only parses; included fragments that are not a whole file may fail for that reason, so compare with the same file in `base`).
- Commands under a minute, at most 3 at once; 16 GB machine.
- Your trees are read-only for you except to try a correction: `/private/tmp/claude-501/s/646697236898/scratchpad/types/{base,s4,s22,s36}` = unpatched, after step 4, after 22, after 36. Diff two trees to see what a group changes.

## What to check, for every Rust item the group's patches add, change, move or remove
1. **Struct** fields added, removed, renamed, retyped: every literal and pattern without `..`, in all of `🧰️framework`, `✏️s`, `🌎️hub`, including tests, fixtures, examples, benches, macros and `include!`d fragments, and files that are compiled into several crates by `#[path]`.
2. **Enum** variants: every `match` without a wildcard, encoder and decoder tables, exhaustive test corpora.
3. **Functions and methods**: every caller: argument count, order, types, `async`/`await`, return type (`?`, `Option` against `Result`), generics, lifetimes.
4. **Traits**: every implementation (also in plugins and test doubles) has new required methods; signatures equal.
5. **Moved or removed items**: every `use`, path, re-export, `mod`, `#[path]`. New `use` exists and is `pub` enough from that crate; the crate has the dependency in its `Cargo.toml`. A new dependency needs `Cargo.lock`.
6. **Derives and bounds**: a new field type satisfies the derives of its struct (Clone, PartialEq, Debug, Eq, Hash, Default, RetireOwned, ToValue, FromValue, serde …) and `Send`/`Sync`/`'static` where needed.
7. **Borrow and move errors** visible by reading the new code: use after move, two mutable borrows, a guard held over `.await`, missing `mut`, temporaries dropped too early.
8. **cfg**: code under `target_arch = "wasm32"`, `not(wasm32)`, windows, linux, macos and feature gates. A helper used in one and defined in the other. Unused imports or variables where the crate denies warnings (check `#![deny]` and workspace lints).
9. **TypeScript**: changed exported types, required properties on object literals, unions with exhaustive `switch`, changed function parameters, removed exports, imports.

Search the whole tree by item name, not only the files of the patch. List each item you checked with the number of places, so a gap is visible.

## Corrections
For each certain error write the smallest correct fix. Deliver corrected copies as `<owner patch stem>.landing.patch` in the ticket's `LANDING-ALL/` (complete replacement of the owner's patch; start from the existing `.landing.patch` if there is one). Never edit an owner's patch. Never loosen a test. Verify with `LANDING_ROOT=<your own fresh clone> python3 LANDING-ALL/land.py apply <group ends in turn>` that everything still applies; `land.py` refuses to pass a group end, so apply group by group. Never run `land.py apply` without `LANDING_ROOT`. Make your own clone with `cp -cRp` from `types/base`, delete it at the end.

## Report
`LANDING-ALL/TYPE-CHECK-<your group>.md`, short plain words: errors found (file, line, why, fix), doubts that only a compiler can settle, items checked with counts, what was not checked. Final message under 200 words. Say what you did not verify.

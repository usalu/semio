# 📋️ Common rules for BIM feature agents (2026-12-23)

- Repo `/Users/ueli/Documents/semio`; follow `CLAUDE.md`. `A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. `T` = this folder. Never close the ticket.
- Plan: `feature-matrix-1223.md` (item numbers) and the four `audit-1223-*.md`.
- Other sessions edit this tree now. Never edit a file listed in `live-overwritten-1223.md`.
- Claim every file before editing (`mcp__repo__claim_add`, agent `bim-features`), release when done. Refused: do not edit, report.
- Shared registry files (mutation tables, utilities, terminology, manifest, args-bridge, menus, play-app, workspace members): do not edit. Append the exact lines and target file to `registry-rows-1223.md` under a heading for your item.
- No git command that changes anything. No compiles, tests or builds, and no `repo` command above 1 GB memory. Search narrowly; the Mac has little memory.
- New code goes in its own crate, named and laid out like its neighbours, at most 262,144 bytes and 32 files, paths under 256 characters. The `✏️editor` and `🧩️entities` crates are full: add nothing there.
- Schema first; multi-language English and German texts; no comments inside definitions; docstrings start with an emoji. No stubs.
- Every feature has a language-neutral fixture test, checked with a third-party oracle where installed (`python3 -I`), else an independent standard-library computation, and say which.
- Before reporting, read your own code as a compiler would (imports, signatures, exhaustive matches).
- Report in `built-1223-<item>.md`; reply in under 10 lines. Everything is "uncompiled" until compiled and tested.

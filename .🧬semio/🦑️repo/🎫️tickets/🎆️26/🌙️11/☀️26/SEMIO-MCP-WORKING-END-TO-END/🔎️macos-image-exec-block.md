# 🔎️ macOS Blocks Exec From the Image Volumes (2026-12-06, since about 21:00)

## Symptom

- Every program started from an image volume below `/Users/ueli/Documents/semio/.cache/b/*/m` hangs at exec: the tools (`t`), products (`p`) and rust (`r`) images were tested.
- The same binary copied to plain `Documents` or to `~/Library/Caches` starts in under a second.
- `repo` refuses with "A program on …/.cache/b/t/m/bun/… did not start within 8 s: macOS blocks programs on disk image volumes mounted inside a protected folder".
- The semio MCP server answers `initialize` (0.64 s), but `tools/list` times out because its backend cannot start.

## Who is affected

- Processes started by Claude (the agent shell, and the MCP servers Claude Code spawns) hang.
- Children of the launchd fleet jobs (`tech.semio.fleet.replica`, the remote-execution sidecar) still start from the tools image: they started minutes before this check.
- A transient launchd job whose program is the consented launcher (`~/.local/share/semio/launcher/bin/repo`) also hangs: the launcher `exec`s into the bun under `~/Library/Caches`, so that bun becomes the responsible process, and it holds no consent.
- A `UserNotificationCenter` alert (410×342, window 446) is on screen. That matches the comment in `🏠️machine-state/🟦️.ts`: programs on such a volume "hang at exec until a consent prompt nobody can answer is dismissed".

## Why the state is not moved autonomously

- `SEMIO_MACHINE_STATE_DIRECTORY` (or the automatic default `~/Library/Caches/semio/state/3f08bbea` when the checkout holds no `.cache/b`) would put the images outside `Documents`.
- Every `image.json` pins the inode ancestry of its mount directory (`mountDirectory`, `ancestry`). A moved image no longer matches and is stranded, as the existing `d-stranded-*` folders show. It would then be provisioned again from nothing: 25 GB of dependencies and 31 GB of Rust, with 28 GB free.
- A symlinked `.cache` is refused by the closure proofs ("Ordinary closure proof ancestor required").

## Needed

The user answers the macOS alert (the consent for Claude's processes). Then the component builds run again and the e2e flow follows.

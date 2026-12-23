# Replica: new files do not reach other machines

## Root cause
The promoted daemon binary (sources e13d499a7060, published 12-21) asks `git log --name-only` over the whole history, with a 10 s limit, before it sends a new path without a base. It takes 16.7 s on g1-m16; the put is then retried silently for ever. Edits of existing files are sent. Evidence: since 17:00 g1-m16 (43 puts), g1-m10 (1297), g1-m15 (555) and g1-m17 (184) sent no put without a base; g1-server, g1-m20 and g1-m21, on the same binary or faster, did. No sign of deletions.

## Fix (g1-m10, publish/🦀️.rs f66330a184e2, arrived here 19:15; not written by me)
- Many new paths: asked once per round, only for those paths (193 paths: 1.8 s here).
- Stuck files: they are in no replica state, so the walk admits them again after a restart.
- Visible: `.cache/f/held-puts.json`, shown by `repo replica status`.
- Over the limit or incomplete history: the journal decides, else held and listed.
- Weak point: a walk round asks up to 2000 new paths at once and may exceed 10 s; those paths are retried in turns of 256 (`publishTurnPaths`), so they drain. Not verified under load.
- Tests exist (engine: held history cases, 150 new files; git: batched paths). I added none. No test was run.

## How a daemon gets it
Workers run only promoted natives. `repo run repo-mcp:install` does not stage onto a worker's daemon (`nativeLocalStageV1`).
1. Normal route, no command here: g1-server applies the fix, runs `repo run repo-mcp:install` (publishes the native), the binary is promoted after its trial, each daemon looks every 5 minutes and hands over to it.
2. State now: newest promoted record is the installed one (fb1d489bee6b); the newer one (be2ef157ec12) is withdrawn ("trial ended"). The server's build needs a consistent tree. A static manifest walk of the `repo` crate on g1-m16 found 14 workspace dependencies that the root `Cargo.toml` does not list and the missing module `🗜️deflate/🚰️inflater/🏃️run/🦀️.rs` (not confirmed by cargo). If the server lacks the same, the authors cannot send it without the fix: deadlock, broken by hand only (authors move code into existing files, or the manual route below).
3. Manual override (against the fleet rule, needs a decision): build with `repo run repo-mcp:install`, then
   `~/Library/Caches/semio/runtimes/bun/<id>/bun "~/Library/Application Support/semio/fleet/entry/boot.mjs" stage-native --binary <built repo>`.
   Effects: self-check, replaces `entry/native/repo`, the daemon restarts onto it; a newer promoted record replaces it later. Risks: unreviewed build of a shared tree, including uncompiled memory-admission changes; the install activates a new repo generation and the graph service of the old one stops, which can hit running builds; memory and disk pressure.

## Side effect
A `repo cargo ... metadata` call of mine at 19:18 started the automatic background reinstall (pid 26074). Not signalled.

## Arrival of other machines' files
369 `#[path]` targets were reported; a resolver that honours inline modules finds 193 missing: 89 were published by g1-server and g1-m20 and arrive with the lag, 104 are unpublished on their authors. No receive-only command exists or is needed.

Own files: `replica-own-unpublished.md`. These two documents are new files and are stuck too. Blocker: g1-m16-610 (confirmed).

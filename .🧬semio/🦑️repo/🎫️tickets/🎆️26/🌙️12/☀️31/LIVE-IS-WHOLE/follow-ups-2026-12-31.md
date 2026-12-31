# 📌️ Seen on the way, not part of this ticket's work

- **writer:** its TypeScript parity test should fail on live: its list uses strings and `sniffs: false`, its fixture objects and `true` (read, 31 December, not run). Same cause as in note.
- **note:** no importer overrides the sniffer, see `papers-note.md`.
- **Plugin history view:** a docstring links to `HistoryPatch::head_edit_id`, which does not exist (`📜️history-view/🦀️.rs:233`).
- **Metal target of the renderer:** by reading it does not use `front_face`, so mirrored objects may be drawn with the wrong side there.
- **`relock.py` (lean-builds):** its working copy lacks stand-ins for `src/lib.rs`, so workspaces with such crates count as "cannot judge"; and it needs a watcher again, or the change set must carry the lock.
- **forms bridge, two space bridges, norm iso16757:** locks whose outside packages would change (`unjudged-locks-2026-12-31.md`).
- **glTF editor, tests:** 12 files below `✏️editor/🎞️retained-import` import `…::schema::composite` from the mutations crate, which mounts the module elsewhere. The library compiles (exit 0 on g1-m17), its tests should not (reading of change-sets, 14:02).
- **25 test-only gaps** of undeclared crates: `undeclared-crates-2026-12-31.md`.

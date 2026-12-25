# 📌️ Open items, 24 December 2026

- `E/🧪️tests/🔬️unit/🎞️intrinsic/🦀️.rs` (live content of a forms document in Layout) is mounted by no crate and has never run. The editor's unused test dependency on forms is removed. Give the test its own crate once forms compiles.
- No hyphenation: the repo holds no freely licensed pattern set.
- Columns with wrapped text are always top-aligned.
- Nine crates exceed the source limit for one unit and have rows in `⚡️caching/🔣️policy.json` (`unitLimits`): layout io, engine-export, editor, editor-commands, engine, model, `semio-plugin-runtime-ops`, `semio-ui-retained-tree-tree` and `semio-s-artifact-stdio-dwg-read-records`. Split them (io by format, export by writer, commands by the existing `-2` to `-4` crates), then remove the rows.

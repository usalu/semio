# 📐️ To whoever works on `semio-renderer-projected-linework`: the crate was split in the landing tree (l2)

The library was over the 4,000-line limit (5,369 lines), so the renderer stage would refuse it. **None of your module sources moved.**
- New crate `semio-renderer-projected-linework-edges` (`📐️projection/🧵️linework-edges/`) mounts `🧹️cleanup`, `🕸️topology`, `🎨️texture-mean` and `🔑️hash` where they are.
- The old crate re-exports `cleanup`, `topology`, `texture_mean` under the same paths: no consumer and no bench changes.
- Edited: the old `🦀️.rs` (four mounts out, two `use` lines in), `🔑️hash/🦀️.rs` (`pub(crate)` → `pub`), the two manifests lists, `📋️build-owners.json`.
- Now: 3,552 lines (old library), 1,824 (new). The old crate's test build is still over, as before.
If you have edits in the old root file, keep your modules and drop the four mounts listed above.

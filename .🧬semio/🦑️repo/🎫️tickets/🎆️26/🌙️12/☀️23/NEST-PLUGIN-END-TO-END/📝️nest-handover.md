# 🪺️ Nest: state and next steps (2026-12-24, 08:25)

Goal: nest 2D and 3D, finished, as a static site in `/Users/ueli/Documents/nest.semio-tech.com` (GitHub Pages layout like `play.semio-tech.com`). The user publishes; never commit or push there. The user first named `remodel.semio-tech.com`; that checkout belongs to Remodel and stays untouched.

## State

| Part | State | Evidence |
| --- | --- | --- |
| 2D engine | tests, Shapely oracle and speed targets pass; density target missed | `📝️nest-planar-report.md`, `📝️nest-density-comparison.md` |
| 3D engine | 41 tests, trimesh/fcl oracle, speed targets pass | `📝️nest-spatial-report.md` |
| 2D artifact | compiled natively at 03:52 before the crate split; split form not compiled; no Rust test has run | `📝️nest-artifact-2d-report.md` |
| 3D artifact | schema and config compiled once; main crate last had 56 errors, fixes unbuilt; then split | `📝️nest-artifact-3d-report.md` |
| Live-edit framework change | compiles; its tests never ran; preview rate not measured | `📝️nest-live-edits-report.md`, `📝️live-edits-review.md` |
| Browser component, 2D | **built in release and described at 09:03** from `~/.rb/nest` (2D only, code from before the crate split) | `/Volumes/SemioBuild/state/b/r/m/components/runs/wdHHUYV/r/report.md` |
| Browser start, site, MCP test | never run | `📝️nest-release.md` |

## Next steps

1. Component from `~/.rb/nest` (`nest-overlay.py`, `nest-component.sh`), then descriptor, catalog, `nest2d` in the browser.
2. Site with 2D only (3D "in progress"), recipe from Remodel: `🐍️site-build-pg.py`, `🐍️site-build.sh`, `🐍️site-publish.py`. Check from a plain file server, then copy to the target.
3. Compile the split 2D and 3D crates for wasm, second component without the raised ceilings, both variants, new site.
4. Tests: nest2d, nest3d, live edits (`semio-plugin-tests-06, 07-3, 09, 13` from the root workspace, `semio-framework-tool-run*` from `🧰️framework/Cargo.toml`), MCP client test.

## Debts to settle

- `semio-plugin-decl-views` exceeds the 256 KiB source limit in the live tree with our change: split the crate.
- `~/.rb/nest` only: raised ceilings for nest crates, trimmed comments, a newer editor method removed. None of this belongs in the live tree.
- Stand-ins for files other machines never published; the originals win: `🚪️io/🧭️route`, `🔤️text-overlay/📏️lines`, `🧭️TiledMapHost/🔎️place-search`, and `forwards_child` / `field_nests` in `🌱️value/🛬️decode/🧳️owned`.
- Puzzle 3d and 5d implement the changed trait but were not compiled (terrain files missing).
- This Mac publishes nothing to the other machines since 2026-12-23, about 18:00 (`📝️nest-replication.md`). Remove the stand-ins before it publishes again.
- Shared files lose nest's entries when other machines' changes arrive: `nest-register.py` restores them.

## Build rules that cost hours to learn

`SEMIO_UNIT_CACHE_REMOTE=off SEMIO_OFFLOAD=never` (not `off`), `--parallelism=4`, everything through `nest-locked.sh`; build from the copy, not the live tree. Every component round leaves a 1.6 GB lane in `/Volumes/SemioBuild/state/b/r/m/u/l`; delete finished ones of our own session (see `lane.json`).

## Update 2026-12-24, 09:55: nest2d opens, the solver does not start

`nest2d` opens in the browser from `~/.rb/nest` (server on port 6046, cabinet example, parts, stock and report windows). **Start Nesting fails at once**: "a step needs more than the program can do at once"; console: `tool run 1 stopped: turn.operation-refused: checksum mismatch in header at offset 20`. No site was delivered, because without the solver it is not usable. Causes to check, in this order:

1. **Operation size.** `🔌️plugin/⏯️tool-run/👥️member-owners-and-visitors/🦀️.rs` (about line 175) never folds a provisional operation above 4096 bytes: it returns "pending" without progress, which ends as a refused step. The nest job publishes the whole layout as one `set-placements` (`🪺️nest/🏃️job/🦀️.rs`, `publish`). Publish it in parts below 4 KiB instead: `retract_to(0)`, `set-placements` with the first rows, then `move-placements` with the rest. All operations of a run are accepted as one history entry, so undo stays one step. Same in 3D.
2. **Operation format.** `OpBinary::encode_op` in `🚪️io/💾️binary/🧬️mutations/🦀️.rs` writes a bare wire value (`encode_wire_value`), while the refusal comes from reading a pack header (`PackRefusal::ChecksumMismatch { segment: "header", offset: 20 }`). Compare with puzzle 3d fill and remodel, which publish operations successfully, and with the macro `original_pack_value_operation_receiving!`.
3. Versions of the tool-run files in the copy (cut from two trees) may not match each other.

Smaller fault: choosing the Nest tool only selects it; the run starts through Actions > Start Nesting.

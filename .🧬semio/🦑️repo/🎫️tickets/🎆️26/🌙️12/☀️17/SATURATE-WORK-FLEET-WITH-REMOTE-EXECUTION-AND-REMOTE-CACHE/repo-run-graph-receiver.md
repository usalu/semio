# repo run: graph receiver `native-receiver-has-neither-fixed-dir-nor` (2026-12-19)

## Cause
- Layout of a partition under `.cache/b/<x>`: backing (`fixed.dir` or `fixed.dmg`), `image.json`, mount root `m`, `usage`, `v`.
- `.cache/b/g` (graph) was never born (no backing, no receipt, no `m`). It holds only `native/` (generation store of the 2026-12-17 seal: `directories.json` 26 MB, `stamps-v3.json`, `generations`, 5424 `build-lock-closures`): the orphaned content of a graph publish (see `graph-storage-backend-refusal.md` 1.5, `ImageMissing("graph")`), written beside an unborn receiver. It is recomputable graph data.
- `removeEmptyNativeReceiverShellV1` (`native-build/storage/cleanup/command/shell`), run for an unborn receiver, only healed content below the root `m`; any sibling entry was refused, so the graph slice read died on every `repo run`.

## Fix
- `removeEmptyNativeReceiverShellV1` now also heals stray sibling content: when every sibling is a plain tree (directories and regular files) and none belongs to the birth protocol (`fixed.*`, `image.json`, `*.partial`, hidden markers), the whole shell content moves to the sibling quarantine `<receiver>-stranded-<ms>` (never deleted), the shell is removed, the receiver can be born again and the graph is regenerated. Links, special entries, a root on another device and birth markers stay refused.
- Vectors: `.../cleanup/command/shell/tests/shell-cases.json` (7 cases: quarantined / removed / refused), test replays them against an independent recursive census (path+content) of the tree before and after. Existing 5 shell tests unchanged. `bun test`: 8 pass.
- Probe on an APFS clone of the real `.cache/b/g`: returns `g-stranded-<ms>/native`, shell gone. The live directory was not touched by me (the quarantine happens when the service reaches the receiver).
- Promoted: `SEMIO_REPO_SEAL=promote repo doctor --only=tools` exit 0, sealed snapshot 0451b8d16168. No Rust launcher change, so `repo-mcp:install` not needed.

## Verification status
`repo run @semio-tech/semio-tech-play:build --dry-run` could NOT reach task planning in this session, not because of the receiver refusal (no `receiver-has-neither` in the new runs), but because the host is saturated (load average about 140 from the running cargo builds, which I did not touch): the graph service makes no progress in phase `source.served` for 120 s and is stopped/restarted (runs 20261219T050310247Z-6054-y4bdyr, 20261219T050051957Z-97937-9x2wal), so it never reaches the graph-slice read. `.cache/b/g/native` is therefore still in place. Re-run the dry run once the load drops (expect: `g-stranded-<ms>` appears, graph partition `g` is born, graph regenerated, 45 tasks listed). The 45-task count is unverified.

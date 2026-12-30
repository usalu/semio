# Replica reds

## Patch (boot-schema-reads), `sh apply.sh` checks, `--apply` writes

- `🔐️consent-stall/🟦️.ts`: the watchdog's `treeWorkMinimumMilliseconds` is read when a sampler is created.
- `🛰️sidecar/📉️file-events`: `writeEvents` in its own schema instead of reading the unit-cache fleet schema at load; the
  test holds it equal to `fileEvents.costs.rewrite`. No importer changes.

Verified in a sandboxed copy: `🔒️boot-schema-reads` 3/3 (was 2/1), file-events 3/3, consent-stall 20/20 (needs `ps`).

## Findings without a patch (owner: sync-ready)

- **Blob copy:** the product rejects a failed last write. The test is polluted by the timed-out test "bounded by the
  daemon itself": its daemon is never stopped and its heartbeat writes are counted by the kill points
  (counting run: writes `[1,2,3,4,7]`; the armed copy has 6 mutations).
- **Rust blob copy:** read only. No path leaves a partial blob under its digest after a failed write, flush or full disk.
- **"bounded by the daemon itself":** not load. Log rotation works; the planted lost round stays by design (folder
  mtime is now, and only a round whose digest is proven published is removed). Old expectation.

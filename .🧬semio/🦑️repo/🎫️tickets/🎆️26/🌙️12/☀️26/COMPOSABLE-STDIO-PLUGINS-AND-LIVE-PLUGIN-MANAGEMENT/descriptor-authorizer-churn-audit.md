# Descriptor retry authorizer source custody

The active `🗑️generated/descriptors-capacity-retry.log` reports an observed byte change in `🧰️framework/🔨️modules/🎠️kernel/📚️plugin-catalog/🟦️.ts`, refuses authorizer bundle publication, waits 250 ms and restarts a fresh snapshot (1 of 6). It then starts the graph service and is again planning the requested target. This is a bounded concurrent-edit retry, not a successful descriptor publication.

The repository owner `⚡️caching/🚀️bootstrap/🛠️tools/🟦️.ts:261–285` captures authorizer and compiler inputs, compiles from captured bytes, verifies its captured compiler and snapshot, then rechecks those captured sources against the supplied workspace root before publishing the immutable bundle. A mismatch fails closed and the staging directory is cleaned. The prior descriptor run log explicitly states that `--snapshot-sources` supplies the graph-planning snapshot while the command subsequently runs against the working tree; this does not establish a leaked snapshot binding in the authorizer path. It does mean concurrent live authorizer edits can legitimately force retries despite graph snapshotting.

The supported current recovery is the existing automatic fresh-snapshot retry, given stable authorizer inputs. No separate equivalent retained-source route or safe intervention was established; do not restart, bypass the source recheck, or disturb another writer. No product files or processes were changed and no heavy jobs were started.

## Exact snapshot execution and current publication

The managed `repo run --source=snapshot` option is distinct from this producer's graph-planning snapshot. Its current execution-source resolver admitted `workspace:components` with an empty output set (`20261228T030225999Z-58348-ydydex`). The parent target is side-effecting and declares no workspace outputs. The snapshot door only issues publication for nonempty declared outputs, so that mode would not materialize the required descriptor pairs in the shared tree. The specialized descriptor stage owns the paired commit. The live retry remains the exact publishing route.

The canonical verifier at 03:00 UTC confirmed the stdio base pair. It rejected nine extension pairs for JSON/Pack mismatch, one PDF pair for unsupported execution protocol, and two missing pairs for documents and video (`20261228T030045562Z-55407-ya4vpy`). At 03:02 UTC the same managed publisher obtained 2,456 MB to read the fresh graph slice. The observer still held the Rust process.

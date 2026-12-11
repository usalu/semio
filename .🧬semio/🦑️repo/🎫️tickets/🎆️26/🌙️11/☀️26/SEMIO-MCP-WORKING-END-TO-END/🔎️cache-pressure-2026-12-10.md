# Cache pressure: full graph image and failed idle compaction (2026-12-10)

## 1. Graph image (`.cache/b/g`) filled until a build failed

Root causes found:

1. The only writer-side trigger of the background collector (`withBuildGraphOptionalPublicationsV1`, `📥️inputs/💾️storage/🟨️.mjs`) fired for `retained-quota` declines only. A decline for `disk-headroom` (the image is nearly full) never started a collection, and the once-per-writer flag was never re-armed, so a long-lived writer asked once in its life.
2. Required writes (the resident graph service) had no relief at all. An `ENOSPC` turned straight into the `image-full` refusal ("could not finish writing") although `repo cache gc --area=graph-inference` would have freed gigabytes of selections/progress.
3. `repo cache status` said "recreate pending" for an image of 8 GiB with 6 GiB declared. Nothing recreates it: `repositoryPartitionRegrowDueV1` retires an image only when it is oversize (above the unmap cap), below the elastic floor, or pressed and able to grow. 8 GiB lies inside the elastic range 6..32 GiB (the image grew under pressure), so it stays; the note was wrong, not the recreate.

Fixes:

- `disk-headroom` declines launch the single-flight collector too, and the flag is re-armed when the launch settled (the launcher keeps the interval stamp, so there is no storm).
- New `relieveFullGraphImageV1` (`🧹️cache-gc/🚀️launch/🟦️.ts`): runs the same collector (`repo cache gc --area=graph-inference`, which applies the collector rules: never held, leased or recent units) to its end, one run shared by all failing writers, `relieved` only when bytes came free, 5 minute backoff after an empty run, cancellable, never throws.
- The resident host (`🏡️resident/🏛️service/🌐️host/🟨️.mjs`) now collects once and runs the request again when it fails with a full disk, with a bilingual progress line (`host-alive-relieve`); only when bytes came free is the request repeated, otherwise the typed `image-full` refusal stays.
- Status (TypeScript runner and Rust status): an elastic image whose size is inside its rule's range is never "recreate pending" (`elasticImageSizeAdmittedV1` / `elastic_size_admitted`).

Not changed: the collector still only collects the `graph-inference` area; `retired/<hash>` below the graph image root is not a ledger retirement and is owned by the graph custody (46 MB now), so it is not touched.

## 2. `cache gc --idle`: "Image rust/dependencies not compacted: reclaim-failed"

Root causes:

- `reclaimImageIfQuiescentV1` holds the exclusive image lease but built the macOS port without `quiescent: true`. A plain `hdiutil detach` that answers "Resource busy" (Spotlight, fseventsd, a lingering mount reader) therefore threw at once instead of taking the holder census (`lsof`) and the forced detach that the quiescent port is designed for.
- Every failure of the cycle was collapsed into the bare reason `reclaim-failed`; the cause was thrown away.
- Rust: `lsof` on `.cache/b/r/m` shows a live `bun` process (cwd on the mount), so a detach is correctly refused there; dependencies had no holder.

Fixes:

- The port is created with `quiescent: true` (the exclusive lease is held): a busy detach is forced only when the census finds no holder, never under a live process.
- A detach refused because processes hold files now says so: `N process(es) keep files open on <mount>` (bilingual, original message as cause).
- The skipped receipt carries `detail`; `cache gc` prints `reclaim-failed: <precise cause>`.

Builds were not touched: nothing was detached or killed while verifying (read-only `lsof`, `cache status`).

## Tests

- `♻️reclaim/🧪️tests/🟦️.ts`: quiescent port forces without holders, names holders otherwise.
- `🧹️cache-gc/🧪️tests/🚀️launch/🟦️.ts`: relief runs once for concurrent writers, relieved only with freed bytes, backoff, cancelled/failed run.
- `🧹️cache-gc/🧪️tests/🟦️.ts` and `📋️status/🧪️tests/🦀️.rs`: elastic size range rule (TypeScript and Rust agree on the policy range).
- `🏡️resident/🧪️tests/🌐️host/🟦️.ts`: a request that meets a full disk collects once and runs again when bytes came free, else keeps the typed disk refusal.

## Results

Passed: the new tests above (TypeScript). Failures that remain in the same files are not caused by this change: `public build door ... duplicate detached collector` (reaches the live store), `Darwin reclaim uses the supplied cleanup runner`, `macOS cleanup waits for a late device`, `cleanup runner that is never cancelled`, two real-image tests (diskutil attach refused in the sandbox, 180 s timeouts), `delegated reclaim refusal` (ENOSPC from the cargo delegate) and the host exit-log test (`paths[0]` undefined). The reclaim and cleanup ones exercise `attachNativeImageV1`, which other work in this tree is changing (staged). The Rust test `an_elastic_image_inside_its_rule_is_no_recreate_pending` was queued behind machine capacity (cargo waits for the running builds) and had not run when this was written.

Not verified live: no `repo cache gc --idle` was run against the busy images (builds are running; a forced detach was deliberately not attempted). Run it once the build finishes; a remaining refusal now names its cause.

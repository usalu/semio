# Native sealed-graph read latency and stale serving

## Result

| Query (release, warm, 2 cpu, load average 11-27) | Before | After |
| --- | --- | --- |
| `show projects` wall | 0.9-1.5 s | 246-353 ms median, 246 ms best |
| `show targets` wall | about 1 s | 252-301 ms median |
| `show projects` CPU (user+sys) | about 0.66 s | about 0.22 s |
| Registry or implementation sources changed since seal | declined `Changed`, silent TS (bun) fallback | served natively from the sealed generation, marked stale |

Wall time is dominated by machine load (load average 11-27 on 2 cpus); CPU time is the reliable signal. The 200 ms wall goal is reached on CPU (0.22 s), not yet on wall under this load. A profiled run shows custody store about 148 ms (was about 500 ms+), implementation capture about 164 ms under load (was about 120 ms idle, 90 percent of it file reads, now stats only), generation read about 36-100 ms.

`show project` and `inputs` could not be re-measured natively here: the current sealed generations (7, 8, 9) carry no `assembly` receipt because the whole graph (5371 projects, 23 MB) no longer fits `maximumAssemblyBytes`, so the native read declines `Unsupported` (printed on stderr, then TS). That is pre-existing and independent of this change. Their budgets exist (below) and are checked against the fixture workspace by the TS latency test.

## Where the time went

1. Custody mount and leases: about 80 percent was the kernel image roster (`hdiutil info -plist | plutil`, 25-50 ms per roster, several per read). The shared reader grants themselves cost 2-3 ms each.
2. Implementation source digest: about 90 percent was reading every file of the TS import closure to derive its key.

## Design

### Cheap proof of the mount (no lease removed)
The three queued shared reader grants (image, mapping, journal) are kept, so the GC guarantee is unchanged. Only the roster spawn is replaced by a witness (`mounted/witness.rs`): a per-boot record under the user cache keyed by backing path, holding boot session, root, backing, volume creation time and the complete Observation. A later open holds the witness only if all of these are identical, and `getfsstat` shows no mount below the root. Otherwise the full roster path runs and records a new witness. Unreadable or incomplete tables never accept.

### Cheap source observation (stat fingerprint memo)
`📋️sources/memo.rs` remembers digest and imports per file under `device:inode:size:mtime_ns:ctime_ns:mode:nlink`. A row is only stored once the file has been unchanged for 2000 ms in both mtime and ctime (racy-settle rule), so a write inside the same timestamp tick cannot be remembered. Any fingerprint difference forces a real read. Non-unix platforms never memoize.

## Safety argument

* GC cannot delete a generation mid-read: shared grants still precede the read; retention keeps the head plus the newest 4 and a 10-minute grace, so a reader that began on the head always has its files for at least the grace period, and GC needs the exclusive grant which our shared grants block.
* Every fragment and manifest read is still digest-verified; a missing piece yields `Incomplete`, which retries the full path.
* The witness only replaces an observation, never the grants: a forged or stale witness can at worst skip a roster, and any change of mount, device, creation time, observation or boot invalidates it.
* The memo cannot return a digest for changed content: identity, size, both timestamps and mode must match and the row was settled when written.
* Residual risks: a same-size, same-mtime, same-ctime rewrite within the settle window is excluded by settling; a ctime-preserving tamper by root is outside the threat model (same as the stat fingerprints already used elsewhere).

## Stale semantics (contract)

`stale = implementation differs || assembly registrySource != live registry digest || sources moved or unobservable`.
* `current` (whole queries, `--graph-policy=current`): the sealed generation is served natively and marked stale, with the authored stale notice in en and de; no re-seal.
* `fresh` re-seals as before. No background re-seal was added: it would spawn work behind a read-only query and compete for the shared build lock; the stale notice names the way to refresh.
* File output (`WholeReport`) still refuses stale unless the publication is held (`OutputScope::accepts`).
* Identity mismatch remains `NoLocalGeneration`, answered natively from `catalogue_names` or the never-sealed message.
* The native path never spawns bun silently: every decline prints an authored message (`graph: the native read of the sealed generation declined (<reason>); the command continues with the TypeScript reader`) in en or de.
* Messages table kept equal in the schema JSON, `🗣️messages/🟨️.mjs` and `🔌️load/🟨️.d.mts`.

## Budgets
`⏲️latency/🎯️budgets/🔣️.json` gained `show-projects` and `show-project`; the TS latency test covers them.

## Not done
Skipping the doubled material recheck and caching the projected catalogue by manifest digest were considered; the final recheck now covers registry and aggregate only (the implementation was already compared at capture).

## Changed files
Under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`:
* `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🍎️mounted/witness.rs` (new), `🦀️.rs`, `attachment.rs`
* `🏗️build/🕸️graph/🔐️authority/📋️sources/memo.rs` (new), `🦀️.rs`, `🔖️receipts/🦀️.rs`
* `🏗️build/🕸️graph/🕰️generations/📖️documents/public_catalogue.rs`, `current_assembly.rs`
* `🏗️build/🕸️graph/🕰️generations/🧬️schema/🔣️.json`, `🗣️messages/🟨️.mjs`, `🔌️load/🟨️.d.mts`
* `🏗️build/🗂️queries/🦀️.rs`
* `🏗️build/📏️incremental/🏎️bench/⏲️latency/🎯️budgets/🔣️.json`, `🧪️tests/🟦️.ts`
* Ticket: `graph-read-latency-measure.py`, `graph-read-latency.md`

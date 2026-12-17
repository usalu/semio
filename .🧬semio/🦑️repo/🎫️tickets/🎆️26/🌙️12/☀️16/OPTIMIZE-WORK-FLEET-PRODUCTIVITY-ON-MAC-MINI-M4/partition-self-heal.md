# Cache partition self-healing

Any cache partition (`.cache/b/<id>`) in a state the current code does not recognise is treated as unborn: it is retained whole as a sibling `birth-<digest>` (the existing atomic same-parent retention of unpublished births, payload preserved, never deleted) and a fresh directory partition is born. Generic, no per-format code; nothing names a disk image or detaches anything.

## Verdict (language-agnostic)
`decideNativeFixedPartitionV1(facts)` over `{anchor, receipt, root, rootDevice, entries}`:
1. `rootDevice=other` -> `refuse-mounted` (bilingual refusal naming the directory and root, operator action: unmount/eject).
2. `anchor=file` -> `open` (the strict opener keeps all its checks).
3. receipt absent, root not a non-directory, entries within `m` plus the `boot-recovery` sidecar -> `open` (existing incomplete-birth path).
4. everything else (receipt without anchor, foreign backing, anchor that is not a file, root that is a link/file) -> `rebirth`.

## Wiring (`🧱️fixed/🟦️.ts`)
- `fixedPersistentState`: verdict `rebirth` -> state `unpublished` (falls into the writer path instead of lstat ENOENT on the anchor).
- `retainFixedUnpublishedBirthV1`: runs under the exclusive lease; `rebirth` is retained even when `image.json` exists or the envelope has foreign entries; tolerates an absent root; emits the one-line EN+DE notice `storage.cache-partition-was-not-in-the-current-format-moved-to-a` (`sayNativeBuildV1`, warn) naming directory and retained path.
- Content written below an unmounted `m` still goes to the existing `<id>-stranded-<ms>` quarantine first.
- New texts in `📖️texts/🔣️.json`; schema `PartitionHealCase` in `🧱️fixed/🧬️schema/🔣️.json`.

## Tests
- `🧱️fixed/🧪️tests/🩺️self-heal/🔣️.json` (13 vectors) + `🟦️.ts`: Ajv schema validation, independent SQLite oracle, implementation, and a real-filesystem observation test.
- `🧱️fixed/🧪️tests/🌱️birth/🟦️.ts`: bindings extended; still passes (unpublished-birth retention unchanged).
- Both pass via `repo test-file`.

## Not covered / notes
- No end-to-end open of a real old-state partition (needs lease/cleanup machinery); the retention path for `rebirth` is wired but only exercised through the verdict tests.
- A foreign mount of another device cannot be created in a unit test; covered by vectors only.
- No Rust twin exists for the fixed opener (the Rust budget reader does not open partitions), so none was changed.
- The disk-image-ban law test currently fails on other agents' still-present legacy directories (e.g. `🤝️shared-worktree/🖼️fixed-images`, `doctor/🔎️probes/💿️disk-arbitration`); none of my files hit it.
- Collector sweep: no sweeper of `birth-*` / `*-stranded-*` siblings was found in source; they are plain sibling directories in `.cache/b` that fleet collect/cache gc should remove, which is unverified.

## Update: foreign mounts are retained aside, not refused
- Verdict gains `retain-mounted` and a fact `holdsRuntime`. `rootDevice=other` now yields `retain-mounted` (whole partition renamed to `birth-<digest>`, the mount follows the rename and ends at the next restart; boot v45 re-attaches only declared names inside partition directories, so it is not re-attached) and only `refuse-mounted` when `holdsRuntime` (precise EN+DE message: reinstall the launcher via `repo install`, restart, then retry).
- `holdsRuntime` is derived, not hardcoded: `nativeFixedHoldsRuntimeV1(directory)` is true when the real path of `process.execPath` (the runtime the installed launcher seeded and exec'd) or of `SEMIO_RUNTIME_CACHE` (the registry's `cache.environment`) lies in the partition. Only evaluated for foreign-mounted roots.
- `retainFixedUnpublishedBirthV1` tolerates `host.dev != root.dev` for that case and emits the notice `storage.cache-partition-with-a-foreign-mount-was-retained-aside-the-mount-ends` (EN+DE). `fixedPersistentState` treats every non-`open` verdict as unpublished.
- Launcher (task 2): `runtime()` in `🚀️launcher/📥️install/🦀️.rs` already falls back, when the seeded bun is missing, to `cached_runtime` (`<user cache>/semio/runtimes/bun/<same digest>/bun`, accepted only when `.toolchain.json` names that digest). No source change was needed; the failure on g1-server means the installed binary predates it. No clean capability probe of an installed binary exists (`--version` prints only the launcher version), so the exception for the runtime partition stays and is documented here; it can be dropped once all workers run a launcher with the fallback. Rust not touched, so no cargo check run.
- Sweep (task 3): new mesh disk-collect tier-5 category `retained-births` (`meshCollectRetainedBirthsV1`, `🕸️mesh/🟨️.mjs`, policy `disk.retainedBirthPrefix`/`retainedBirthAgeMilliseconds`=1 h, texts `mesh.retained-birth-removed|kept`). Runs only below the reclaim trigger like the other tiers; keeps a `birth-*` directory that is a mount point (device differs, `ports.mounted`, nested mounts) or was written within the hour, so a renamed mount is never deleted through. Test "collect removes quiet unmounted retired birth partitions..." added.
- Tests: self-heal vectors now 16 (new `retain-mounted`, runtime-partition refusal, runtime partition without mount) plus a real-path test of `nativeFixedHoldsRuntimeV1`; mesh suite 47/47. `repo test-file` fails here only because `ajv`/`typescript` are not installed in the worktree `node_modules`; I ran with temporary symlinks (removed) to the pai cache: self-heal 3/3, birth 1/1.
- Disk-image-ban law still fails only on other agents' legacy files (`fixed-images`, existing mesh test lines 317-374, ...), none from these changes.
- Not covered: a real foreign mount cannot be made in a unit test, so the mounted rename path is covered by vectors and reading only.

## Update: an envelope without anchor is always reborn (g1-m07)
- Cause: the verdict mapped "no anchor, no receipt, only `m` (+ `boot-recovery`)" to `open`, and `retainFixedUnpublishedBirthV1` then threw "Exact inactive incomplete fixed envelope required" (reference 6d1fb653) when its strict incomplete-birth check (exact `m`, same device, directory root) did not hold, e.g. an `m` that is a link or on another device, or an empty shell.
- Verdict now: `anchor=file` -> `open`; otherwise `rebirth` (foreign mount: `retain-mounted`, or `refuse-mounted` for the runtime partition). The incomplete-birth entry list is no longer consulted by the verdict.
- Retention of a reborn partition no longer requires a directory root on the same device: root stamps are lenient (`looseStamp`, tolerates link/file/absent roots; `fixedStamp` threw on a link), the original/after-rename stamp comparison is kept, and the same-device/directory checks apply only to the non-reborn legacy-image path.
- Vectors: bare root, bare root with sidecar and empty shell are now `rebirth`; new vector for a bare root whose `m` is not a directory. SQL oracle simplified accordingly. Self-heal 3/3, birth 1/1, paths 1/1 pass (with temporary symlinked `ajv`/`typescript`, removed; the background reinstall had meanwhile installed real ones and my nested links were removed too). The receipt/existing fixed tests need the repo runner (invocation env) and were not runnable directly.
- Not covered: retention of a real no-anchor partition end to end needs the lease machinery.

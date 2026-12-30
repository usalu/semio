# Speed of the read-only `repo` commands (2026-12-22, g1-m03, installed generation b9a889de, host load 8-19, build running)

Scripts: `measure-reads.py` (4 runs each, 5 s limit), `trace-reads.py` (processes and output times). `sample` cannot examine processes from the agent shell, so CPU attribution uses wall/CPU times and the per-section `fleet status`.

## Measured (ms, median of 4; cpu = user+sys)

| command | median | max | cpu | where the time goes |
|---|---:|---:|---:|---|
| `--version`, `--help`, `run-record show`, `tools list`, `cache status`, `session list/status`, `serve status/list`, `bench/conformance/incremental/concurrency list`, `land status` | 9-59 | ≤177 | 7-20 | fast |
| `claim list` / `claim who` | 84 / 88 | 129 (8 spaced runs: 157-553) | 15 | waiting on NFS |
| `inputs` | 113 | 117 | 90 | native graph read refused (`partition image graph is missing`), exit 1 |
| `leases status` | 131 | 132 | 23 | mostly waiting; not traced further |
| `show project/targets/projects`, `graph` | 143-277 | 756 | 83-98 | same refused graph read, exit 1: broken, not only slow |
| `capacity status` | 161 | 263 | 342 | head lines at ~140 ms (host sample interval), sealed drift in parallel |
| `service host status` | 271 | 327 | 199 | asks the running graph service |
| `doctor` | 279 | 742 | 176 | 12 readers, exit 1 = findings |
| `remote-execution status` | 355 | 480 | 92 | answer of 192.168.178.70:8980 (inferred) |
| `fleet status` | 506 | 722 | 764 | 400 ms interactive budget of the shared-store readers; CPU mainly source tree hashing (below) |
| `remote-cache status` | 911 | 1179 | 10 native | waiting; HTTP to 192.168.178.70:6094 (inferred) |
| `limits <file>` | 1192 | 1723 | 36 | waiting after "reading physical source paths"; cause not established |
| `scheduler status` | 1362 | 2015 | 1538 | falls back to bun (bun -> loader -> loader, ~1.2 s): sealed binary and tree differ |
| `fleet broken` (no verb), `fleet mesh status` (no such verb), `fleet hostname`, `land baseline --list` | 1400-2600 | 5005 | ~1700 | bun fallback; all end in errors (usage, usage, the promoted snapshot does not know `hostname`, `tool-image-entry-lies-outside-the-roots`) |
| `tools verify`, `preflight`, `remote-cache evidence` | >5000 | | 750-1300 | bun fallback: 1.7-3.7 s until the command starts (implementation sources) |
| `fleet why-not-ready` | >5000 | | 45 | waits on the store, then "The fleet store could not be read." |

## Causes proven

- Claims: from Python on the store, 4 rounds: list origins 16-235 ms, stat of 23 claim folders 118-1494 ms, list own claim folder (3568 entries, half are `._*`) 18-959 ms. `list`/`who` waited up to 2.5 s for all of it (and up to 5 s for the store probe).
- Fleet tree code: `.cache/f/fleet-sidecar-closure.json` has 2025 entries (Dec 3), 0 match the files today (2005 stale, 20 gone), so every `fleet status` read, hashed and import-scanned 26 MB of sources. Nothing writes that file any more; the TypeScript test asserts that readers do not.

## Changes

- `Directories::look` (file-claims): the local copy is `.cache/f/claim-model/index.json` (no replica mirror exists besides it). With a copy, probe plus read get `mirrorRefreshMilliseconds` (250); the rest is answered from the copy, with the existing `stale` / `read.stale` age. Without a copy, the full deadline as before. `claim list` and `who` use it; `list` no longer derives an agent identity. `add` and `release` are unchanged (full resolve, full read, confirming read).
- Fleet tree code: the reader keeps its own memory `.cache/f/fleet-status-closure.json`, also when the walk is stopped, and never writes the sidecar file.

## Not changed (findings)

- `capacity status`: remaining cost is the host sample interval and parsing the sealed receipts (120 443 rows, see `slow-read-only-commands.md`); same for the `sealed` reader of `fleet status` (~100 ms CPU). A cached digest of verified receipts would remove it: not small.
- The bun fallbacks disappear only when the installed generation matches the tree; structurally, read-only verbs should verify only the schemas they read.
- `fleet why-not-ready` and `remote-cache status` need the same local-copy-with-age treatment.
- macOS `._*` sidecars double the claim folders on the store.

## Unproven

- Nothing was compiled or run in Rust. No after timing.
- 250 ms may mark a healthy but busy store as stale when the own claim folder has to be listed again.
- The fleet memory only fills when a walk runs long enough to write (the 400 ms summary budget may cut the process first; `--detail` or `--section=fleet` always fills it).
- The TypeScript claim command still waits for the full deadline.

## Second pass (2026-12-22)

After-times come from an unoptimized test build of `repo`, before-times from the installed optimized generation; 4 runs, median/max in ms, variable NFS latency and load 6-9.

| command | before | after (unoptimized) | note |
|---|---|---|---|
| scheduler status | 1362/2015 | 22/38 | native; text equal to the Bun output |
| fleet why-not-ready | >5000, "could not be read" | 2530/2585 | 2.5 s budget, answered workers plus a timeout line; 1.57 s with all 22 workers when the store is quick |
| limits <file> | 1192/1723 | 1409/3626 | not faster; fleet peaks now bounded to 700 ms with an honest line, the rest of the variation is not located |
| claim list | 84/129 (spaced 157-553) | 357/455 | warns that the copy may be out of date |
| claim who | 88 | 428/431 | |
| fleet status | 506/722 | 599/825 | tree memory now 3735 entries and stable |
| land baseline --list | exit 1 | exit 1 until the next promotion | live source resolves the root and captures 4074 files |

### Causes

- `scheduler status`: the native handler required sealing mode `live`, which the sealed policy does not have.
- `land baseline --list`: our fault, no tool image is missing. The empty folder `🧰️framework/🧰️framework` (Dec 18, not deleted here) made `landImageToolRootV1` take `🧰️framework` as the workspace.
- `fleet hostname`: needs `apply`; it printed the usage of `fleet status`.
- `fleet why-not-ready`: all origins were read one after another under one 5 s deadline.
- `limits <file>`: every origin's `memory.json` was awaited.
- Fleet tree memory: written only at the end of the walk, so a process leaving at its deadline kept nothing.

### Before `tools verify`, `preflight`, `remote-cache evidence` (one profiled `tools verify`)

Native front 90 ms (mesh ensure 29 ms, door spawn 28 ms); Bun door boot and module load up to the capacity gate about 1.7 s; capacity wait 1.3 s (host was swapping, load dependent); module load up to "Reading the sources" 1.3 s. A fix is a native port of these commands or a Bun door that answers reads without the capacity gate (the latter sits in host capacity). Not changed. The profiled run was interrupted after 12 s; before that it dropped a torn, unowned cache `.cache/b/o`.

### `._*` files

AppleDouble files (magic 0x00051607) holding `com.apple.provenance`: macOS attaches that attribute to files a tracked process creates, and this NFS mount stores attributes as a companion file. The attribute is system protected, so the writer cannot reliably prevent it. Options, none verified: fewer files (one append log per origin instead of one file per event), or the writer removing the companion of the file it just published. Nothing was deleted on the store.

### Failing tests not from these changes

- repo-cli: `workspace_help_is_answered_from_the_compiled_registry_without_a_checkout`, `root_hygiene_accepts_language_on_either_side_of_the_route`.
- fleet-status TypeScript: 6 of 52 (finding text `worker-cache-refused-retired` unproduced, seeded golden corpus, no fleet store in the fixture command test, among others). Not compared against an unchanged tree.

### Unproven

Release-build times; behaviour with the store absent (not unmounted); the TypeScript twin of why-not-ready and of the fleet peaks has no read budget.

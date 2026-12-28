# 🗑️ `retained-births`: which set-aside folders may go (stage `~/.local/share/semio/retained-births-stage`)

Order: `partition-use-stage`, `mesh-read-parts-stage`, `emergency-ends-fleet-jobs-only-stage` come first (`after` in `stage.json`); `partition-use-mesh-stage` and `reclaim-report-stage` sit on top. The mesh files are based on `mesh-read-parts-stage` as it stood on 27 December 16:04; if it changes again, rebase. Nothing ran; the Python oracle agrees on 46 cases and the scripts transpile.

## When a set-aside folder may go

First matching row wins; `meshRetainedVerdictV1` and, for the last row, `meshRetainedJudgeV1`.

| Rule | Result |
| --- | --- |
| mounted | keep |
| holds `fleet`, `m/fleet` or `v/fleet` (a deactivated directory partition keeps its content in `v`; any name, any mark) | keep |
| holds nothing but measurements | keep |
| marked by the emergency reclaim (`<name>.condemned`, which names the partition) | goes without the 24 h only for a derived partition (`rust`, `tools`, `graph`, `dependencies`, `nx`, `leases`); `products`, `diagnostics`, `state` or no name: keep. A `rust` **image** does wait the 24 h |
| holds an image and the mark or the note names `rust` | after the 24 h it goes, if `partitionUseV1` answers `free` |
| a file written within 1 h | keep |
| the time of the move cannot be told or is ahead of the clock | keep |
| moved less than 24 h ago | keep, at any free space; marked `waiting` if it would go afterwards |
| empty, or its partition class can be made again (table below) | goes, if `partitionUseV1` answers `free`; `in-use` and `unknown` keep it |
| everything else | keep until somebody decides |

Time of the move: the number in `-stranded-<ms>`; for `birth-` and `torn-` the ctime of the folder. A rename sets it (measured on APFS by remote-cache-exec; the stage has a test that proves it where it runs; not yet run, Linux unproven). Later changes of the folder only move it forward. On Windows `partitionUseV1` always answers `unknown`, so this step removes nothing there.

The emergency reclaim takes a set-aside `birth-` folder only if this step would remove it.

## Measurements (`r`)

`build-telemetry` and `timing` (peaks and times of units) are made by nobody again. Chosen: an **exception**, not a copy: when a folder would go, everything in it is removed except these two folders (also under `m/` and `v/`), which stay where they are; the folder is then listed and kept (`measurements`). No second place and nothing to move. It is judged by content, so it holds for a folder of any name. Size: `build-telemetry` is bounded at 32 MiB (`🚧️limits`); a bound for `timing` I did not check.

**Our decision: measurements inside an image are given up after a day.** A set-aside `rust` image goes like other content that can be made again; keeping up to 10 GB on a worker for good because small measurements might be inside costs more than they are worth. The exception holds only where the two folders can be seen, in plain folders. An image that neither a note nor a mark names stays.

Not covered: the emergency reclaim's removal of the **live** `rust` partition still takes both folders with it.

## What is listed

Every folder matching the name pattern directly below `.cache/b`, kept or removed: name, size, age, origin, reason, in English and German (`retained` of the collect result; `torn-` folders with an image, which the guard stages of remote-cache-exec now keep, are among them). `retainedSummary` says how much waits for its 24 h (**a worker short of space carries it for up to a day; a person may remove it earlier**) and how much stays for a decision.

Origin comes from, in this order: the note beside the folder; the name (`-stranded-`, `torn-`); the `.condemned` mark; a line of `collect.jsonl`; else "origin unknown".

## The note a mover can leave (for remote-cache-exec; their files are unchanged)

After the rename, write `<folder>.origin.json` beside the folder, never inside it (that would change its ctime):
`{"version":1,"step":"<function name>","cause":"stray-write"|"torn-receiver"|"unpublished-birth"|"emergency","partition":"<rust|tools|graph|dependencies|products|state|diagnostics|nx|leases>","atMs":<now>}`
The emergency reclaim writes it in this stage. Missing: `imagelessMountSettledV1`, `quarantineNativeFixedStrayRootV1`, `retireNativeTornReceiverV1`, and the unpublished-birth retention (`retainFixedUnpublishedBirthV1`), whose `birth-` folders otherwise show "origin unknown". remote-cache-exec adds the writers, with `partition`, in a stage of its own; until then the origin comes from the name. The 24 h never depend on the note.

## Set-aside folders nobody collects

Only direct children of `.cache/b` are judged. These can lie elsewhere and stay:

- `<partition>/m-stranded-*` (`🖼️fixed-images/🟨️.mjs`, l. 91).
- `<receiver>/<root>-stranded-<ms>` (`quarantineStrandedNativeRootEntriesV1`).
- `torn-<digest>` and `<name>-stranded-<ms>` beside a receiver or fixed image that is not below `.cache/b`, such as a compiler lane under `~/.l` (`retireNativeTornReceiverV1`, `quarantineNativeFixedStrayRootV1`; inferred from their `dirname(directory)`).

## Who makes these names

| Name | Made by | Holds |
| --- | --- | --- |
| `<p>-stranded-<ms>` | `imagelessMountSettledV1` (machine-state), `quarantineNativeFixedStrayRootV1` (also from `birthProductsPartitionV1`) | the entries that were below the bare `m` of partition `<p>` |
| `birth-<digest>` | unpublished-birth retention (`payload: preserve`); the emergency tier's own set-aside before it empties it | a whole partition folder, possibly with its image |
| `torn-<digest>` | `retireNativeTornReceiverV1` (with `partition-delete-guard-stage`: everything but an empty envelope stays) | a receiver |

`<root>-stranded-<ms>` from `quarantineStrandedNativeRootEntriesV1` and `m-stranded-` from fixed-images lie inside a partition folder; this step does not see them.

## Class table

| Name | Content (ledger areas) | Made again by | Verdict |
| --- | --- | --- | --- |
| `r` | cargo home, cargo targets, unit cache, Nx task artifacts, temporaries | cargo and Nx builds, downloads | remove |
| `g` | graph facts, indexes, journals | graph inference from the sources | remove |
| `d` | `node_modules` generations, remote-execution blobs and action roots | install from lock files; blobs fetched again | remove |
| `t` | pinned toolchains | `repo tools setup` (network) | remove |
| `n` | Nx graph namespaces | Nx | remove |
| `l` | lease data | empty start | remove |
| `p` | Bazel outputs, actions, pool, semio actions, compile caches **and the fleet cache server index** | builds, except the index's knowledge | remove only if the top entries are `bazel`, `semio`, `tmp`; else keep |
| `s` | persistent machine state | nothing | keep |
| `o` | diagnostics, test captures | nothing (past evidence) | keep |
| `c` | lease catalogs, claims, queues | not safely | keep |
| `birth-`, `torn-`, other | unknown (inside an image nothing cheap can look) | unknown | keep |

Kept means: never removed by itself. There is no cap: a worker can fill up with kept folders, and only the report says so; `blocked` says `kept-for-decision`.

## g1-m08, `r-stranded-1798319031966` (10.36 GiB, 123,547 files)

- Read from the log: on 26 December 11:01 the emergency tier removed the `rust` partition (0.04 GiB) as rebuildable; the folder was set aside on 26 December 22:03 (its name), and `retained-births` removed it on 27 December 06:02.
- Inferred: written below `.cache/b/r/m` while no rust image was mounted there, so Cargo or Nx output, which can be made again.
- **Unknown:** the log lists no paths. Nothing shows what was in it, and it is gone. Whether it held only build output cannot be proven.

## Also in this stage

`disk-recovery/leaked-births` removed `birth-<24 hex>` after 1 h without a write. Now: 24 h counted from the ctime too, `partitionUseV1` must answer `free`, and the mark or the note must name `rust`, `tools`, `graph`, `dependencies`, `nx` or `leases`. Without that the folder is kept and listed. Until the other writers exist, only folders the emergency reclaim set aside from `rust` or `nx` can go this way.

## Still open (decisions for the main session)

- The emergency reclaim still removes the **live** `products` partition, with the fleet cache server index, and the live `rust` partition with its measurements, under the hard floor.
- With `partition-delete-guard-stage`, `retireNativeTornReceiverV1` deletes at once only an empty envelope; everything else stays as `torn-`. Without that stage (live today) it drops any plain torn tree at once.

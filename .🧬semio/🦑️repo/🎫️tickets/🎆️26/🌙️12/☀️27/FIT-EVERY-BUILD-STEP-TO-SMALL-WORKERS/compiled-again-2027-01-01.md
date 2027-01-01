# 🔁 Which units are compiled anew although the same source was built before

Reading only, 1 January 2027, first version 00:50. Sources: outputs and result lines of play's carried jobs after the macro repair (`compiled-again.py`), and the evidence the cache server keeps when two Macs store different results under one key (`repo remote-cache evidence`, 27 entries for units, 30 and 31 December; the server keeps only the newest 16 per kind).

## Play's components (so far one component, four jobs)

| Job | Compiled | Own store | Shared cache | Missed with a name | Not named | Job time |
|---|---|---|---|---|---|---|
| g1-m10, second | 10 | 0 | 797 | 2, the component's own last crates | 8 | 410 s |
| g1-m07 | 6 | 0 | 765 | 0 | 6 | 165 s |
| g1-m10, third | 5 | 764 | 0 | 0 | 5 | 115 s |

## The list, by the time behind it

| What | Time behind it | Cause | State |
|---|---|---|---|
| The last two crates of every component | about 260 to 290 s for stdio-media, in every component not built before | new by nature, no path in them | not a fault of the cache; the size of `semio_hub_stdio_media` (peak 2,960 MB) is the lever |
| 5 to 8 units per job without a name | less than 115 s, the whole third job | unknown: a miss line appears only when a similar older entry exists; none of them was stored, in the second and third row | the cache program should name every unit it compiles |
| `wasmtime`, `wasmtime_wasi`, `wasmtime_wasi_io` | not measured; native builds of the host, not play's component part | same key, but another hash of the crate in the compiler's output (16 bytes); everything above goes by that hash | 10 of the 27 entries; cause open, see below |
| `semio_s_artifact_stdio_contract_part21`, `semio_framework_dsl_record_derive` | not measured | one of the two Macs compiled without the neutral folder name `/semio/module` | one entry each, 31 December about 18:00; may be two versions of the cache program |
| `semio_os_store_*`, `semio_os_dsl`, `semio_plugin_abi` and others (13 entries) | probably none | a few hundred bytes differ, the crate hash does not | nothing above is compiled again |
| only the messages differ (2 entries) | none | | |

## wasmtime

- Its macro crate `wasmtime-internal-component-macro` 47.0.4 sets the very same `DEBUG_OUTPUT_DIR` in its build script. So the repair of tonight applies to it as well. It has its own debug switch, `WASMTIME_DEBUG_BINDGEN`, which the repair does not know: with it set, the macro would fail to write. Nobody sets it in the repo. To add.
- Tested by hand and refuted: an absolute path in the generated code (`include_bytes!` of the files the macro read) does not change the crate's hash (`macro-path-trial/crate-hash-and-paths.py`).
- Whether the hashes still differ after tonight's repair is not known: all entries are older than it.

## The Mac's own store

The run on g1-m10 that found nothing in its own store followed a run ended for memory. The next one, after a run that ended well, took 764 units from its own store. That fits the ended run as the cause; how it loses the store is not known.

**Correction by play's second case:** g1-m22 ended a run for memory at 23:58:01 and the next one, at 00:01:17, still took 653 units from its own store. So an ended run alone does not explain it. The gap was three minutes there and 46 seconds on g1-m10. Open.

## Second version, 01:40: fifteen jobs, seven more components

`compiled-twice.py` compares every job with those that had ended before it began.

- **No crate of a component was missed after another job had built it.** What the jobs compile now is new: 16 to 107 crates per component that no job since the repair had built.
- The only two names missed although built before, `wit_bindgen` and `semio_plugin_abi` in `play-proof-4` on g1-m22, are the first build of the describing tool (native) since the repair.
- **g1-m22 has the repair:** its component part missed nothing.
- Without a name there remain 2 to 8 compiled units per job, in the full repeats of stdio-media 5 and 6 (115 s and 105 s in all).
- Limits: crates are compared by name, not by target or features; the counters are those of the whole Mac; jobs that ran side by side do not see each other.
- So the time of a component, 10 to 23 minutes for these, is now its own new crates and no longer the cache.

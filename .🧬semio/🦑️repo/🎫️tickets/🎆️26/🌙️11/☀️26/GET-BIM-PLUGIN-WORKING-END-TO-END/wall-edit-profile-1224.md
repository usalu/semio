# One wall edit in the BIM guest worker, component 1223e

## Result

- The guest worker was busy **3443 ms** of a 5922 ms capture (second capture, taken at higher load: **4451 ms** of 5926 ms).
- Two **full** refreshes are 92 % of it: 1364 ms and 1802 ms (1967 and 2034 ms in the second capture).
- **`ModelInferenceSession::step_cold` runs in both** and is on the stack for **2800 ms = 81 %** (3551 ms = 80 %): 1190 of 1364 ms and 1610 of 1802 ms. Everything else together is **643 ms**.
- **One guest turn lasted 1740 ms**, the next longest 731 and 541 ms (`semio.hop.worker.guest`, 142 turns, 3436 ms).
- **No function is named.** Numbers below are by wasm-function index, with source-file hints for some.

All times are measured V8 samples (33 627 and 17 420), each weighted by the interval to the next sample, on a loaded machine (load average about 10 to 12 while analysing; the second capture was taken at higher load). One run per capture, so no spread. Inclusive times overlap and do not add up.

## Method

- Input: `🗑️generated/acc/shares2/edit.json` (main), `shares/edit.json` (second). The guest worker is the thread holding the samples of module `wasm://wasm/33f858f6`.
- Component: `~/.frz/bim-component-1223e`, core at offset 13618, 217 978 429 bytes, sha256 `b595dfce70b8…` (verified). It has no `name` section, DWARF or symbol table.
- Script: [bim-wall-edit-profile.py](bim-wall-edit-profile.py) `<edit.json> <component.wasm> [names.json]` (peak about 100 MB).
- **Source hint** (`~file`): the function body takes the address of a Rust panic `Location` in that file. This proves the code contains a panic site from the file, possibly inlined or generic code. It is **not** the function's name. 895 of 4629 sampled functions have a workspace hint.
- **Phases**: main-thread `semio.hop.*` spans, matched to worker samples by timestamp.

## Mapping coverage

- Named: **0 of 4629** sampled functions, 0 % of samples.
- Source-hinted self time: **35 %** (1206 of 3443 ms). Unhinted: 65 %.
- Body matching against the rlibs was tried and stopped for memory. The first version was killed (it held 14 GB, mostly compressed), the streamed one was stopped while growing. No names came out of either.

## Busy time by window (measured)

| Window (start after capture start) | ms | second capture ms |
|---|---:|---:|
| full refresh at 159 ms | 1364 | 1967 |
| full refresh at 1668 ms (starts 12 ms before the `analyseModel` call) | 1802 | 2034 |
| no open action or refresh span | 88 | 117 |
| `canvasPointerUp` | 46 | 72 |
| `analyseModel` | 36 | 58 |
| `canvasPointerDown` | 33 | 70 |
| `canvasPointerMove` | 30 | 54 |
| partial refreshes together | about 43 | about 78 |

By kind: guest wasm 3380 ms, JS and native 58 ms, other wasm 1 ms, garbage collector 1 ms.

## Phases asked for

| Phase | What the profile supports |
|---|---|
| BIM inference (`step_cold`) | **2800 ms**, measured inclusive. Identified by the panic sites at lines 548 and 556 of `🕸️model-graph/📡️session/🦀️.rs`, both inside `step_cold` (`[265872]`, which may be a caller it is inlined into). |
| Whole model or not | **Not decidable.** `step_cold` walks the `kinds::ALL` graph but narrows it by the run's demand and touched paths. The profile does not show which. Two passes of 1.2 and 1.6 s for one wall suggest little is reused; that is an inference, not a measurement. |
| Command decode, mutation apply | Not separable. The action windows total about 145 ms, an upper bound only if this work runs inside them. |
| Store, history, hashing, compare | Not separable. |
| Solids, meshes | Not separable. |
| Plan, section, schedule, outliner, properties projection | Not separable. The only BIM view file hinted is hidden-line removal (below). |
| UI encode | Not separable. |
| Allocation, drop | Not separable as a total. Hinted retirement and close files are at least 278 ms of self time (160 + 88 + 30). Allocator functions carry no hint. |

The last five rows outside inference share the 643 ms; parts of them may also run inside `step_cold`.

## Top self time

Sampled index clusters (measured):

| Index range | ms | second | What is known |
|---|---:|---:|---|
| 660000 and up | 1440 (42 %) | 1814 | end of the index space, mostly unhinted, several are leaf functions. Possibly allocator and memory routines: **unverified**. |
| 337000 to 343999 | 1307 (38 %) | 1721 | hints: retirement, work control, numeric scratch index, 2D booleans |
| all other | 620 | 804 | |

| Function | ms | Source hint |
|---|---:|---|
| `[662286]` | 168 | none |
| `[661671]` | 151 | none |
| `[662294]` | 121 | none |
| `[342795]` | 100 | `value` ordered numeric scratch |
| `[662285]` | 96 | none |
| `[337910]` | 81 | `value-control-contract` producer |
| `[337939]` | 79 | `value-control-contract` work-action operation |
| `[662036]` | 76 | none |
| `[662046]` | 74 | `value-retirement-frontier` core |
| `[661667]` | 74 | `value-retirement` |
| `[337928]` | 72 | `value-control-contract` work-action operation |
| `[342242]` | 69 | `2d-booleans` |
| `[662050]` | 64 | `value-retirement-frontier` core |

Self time by hinted crate (ms): retirement-frontier 160, control-contract work-action 158, `value` numeric scratch 131, 2d-booleans 119, control-contract producer 93, value-retirement 88, retained-work 82, paged-list 62, BIM spaces hidden lines 54, close-start 30, geometry collision 29.

## Top inclusive time

By function (ms, share of busy): `[530374]` to `[13661]` are the entry chain (about 3180 to 3200, 93 %). Then:

| Function | ms | Source hint |
|---|---:|---|
| `[265871]` | 2802 | none |
| `[265872]` | 2784 | model-graph session (`step_cold`) |
| `[264359]`, `[264360]` | 2776 | `os-inference` driver (`[264359]`: lines 341, 342, `step_field_cold`) |
| `[265965]` | 2764 | none (24.7 kB, about 633 call sites) |
| `[338058]` | 2468 | none |
| `[7921]`, `[7923]` | about 2330 | reactor turn lifecycle, cleanup turns |

By hinted crate on the stack (ms; a lower bound per crate, only hinted frames count): plugin ABI, wit bridge, reactor turn, actor host about 3180; instance app 2964; tool contract 2846; BIM inferences session 2800; os inference driver 2776; retained command operation 2354; job worker about 2320.

## Next step: names

A link map from the next build names that build's indices. It applies to these captures only if its core is byte-identical to `b595dfce…`; otherwise capture the edit again on the new build. Then pass `{"index": "name"}` as the third argument of the profile script.

To name these captures without a new build, run [bim-wasm-body-match.py](bim-wasm-body-match.py) on a free machine (not while another build links):

```
cd <ticket>/🗑️generated
MATCH_LIMIT_MB=2000 python3 -I ../bim-wasm-body-match.py "$(rustc --print sysroot)/lib/rustlib/wasm32-wasip2/lib" acc
python3 -I ../bim-wall-edit-profile.py acc/shares2/edit.json ~/.frz/bim-component-1223e/semio_hub_bim_component.wasm names.json
```

- It streams `~/.frz/bim-symbols-1223e.tar.gz` and unpacks nothing to disk. It matches only the 4518 distinct bodies sampled, then names callees from call sites.
- **It has never finished.** Its peak memory is unknown: it passed 260 MB a third of the way through. The limit checks resident size only, which missed the compressed memory last time, so watch the process footprint. The candidate cap (24 per body) was lowered after the last run.
- Names are reliable only if the reported call-site check shows no `bad` entries.

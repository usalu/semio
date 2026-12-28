# 📦️ Size of draw's wasm, and the release build (by reading, 24 Dec)

Source: the finished products of cut `3cedd06ac45f` (`.cache/b/p/m/c/3cedd…`, read only) and the run records of its build.

## Draw component: `semio_hub_draw_component.core.wasm`, 193.0 MB
- Code 175.7 MB (168 MiB), 571,397 functions. Data 15.0 MB. **No name section**, so no exact size per crate.
- 74 % of the code (129.7 MB, 508,219 functions) is a further copy of a function with the same opcode sequence, differing only in immediates (offsets, sizes, call targets). Byte-identical copies are only 8.0 MB. This is monomorphised and derived code.
- Sizes: 221,281 functions ≤ 64 B (6.7 MB), 203,641 ≤ 256 B (29.5 MB), 113,415 ≤ 1 KiB (57.3 MB), 27,881 ≤ 4 KiB (50.0 MB), 5,179 larger (32.3 MB). The 1,000 largest are only 11.7 MB: there is no single fat function.
- Attribution by panic location (`file.rs` referenced by a function; 72.1 MB of 175.7 MB can be attributed, the rest has none):

| Where the code panics | MB |
|---|---|
| value framework (retirement, retained clone, native receive/encode) | 26.9 |
| `core`/`alloc`/`std` | 13.1 |
| `control/contract` | 8.4 |
| job framework | 5.1 |
| plugin framework | 3.6 |
| os store | 1.7 |
| os products | 1.4 |
| draw itself | 1.3 |

This says whose generic code is instantiated, not for which type or by which crate. Stdio and draw types drive the copies without showing here.
- Exports: 108 functions, all component interface entry points (codec, reactor, jobs, checkpoint, …). There is no spare-export problem; each interface keeps its implementation alive (e.g. the codec's SQLite path).
- Stdio: the hub lock graph below the component holds 275 stdio crates (87 pdf, 49 semio hub, 32 dwg), pulled by draw's import (`…-read`) and export (`…-write`) crates. Their share of the code cannot be measured without names. (The lock graph includes dev-dependencies of workspace members.)

## Engines (they keep names)
| | file | code | name section |
|---|---|---|---|
| node graph | 24.0 MB | 9.0 MB | 13.0 MB |
| surface | 13.7 MB | 5.7 MB | 6.6 MB |
| editor | 6.3 MB | 3.5 MB | 1.5 MB |

- Each of the three carries a font and SVG stack (`skrifa`, `read_fonts`, `usvg`, `ttf_parser`, `rustybuzz`): about 1.7 MB per engine, 5 MB of their 18 MB of code.
- `value_retirement` is 1.2 MB in node graph and 0.7 MB in surface; `serde_json` 0.3 MB in each of those two.
- Repeated generics (same path, type arguments removed): 2.0 MB beyond the first copy in node graph, 1.2 MB in surface; largest is `serde` struct deserialisation (0.15 MB each).

## What the release profile sets
From `🎚️mode/🦀️profile` (release component links are lean by default) and `.cargo/config.toml`:

| | opt-level | LTO | codegen-units | debug assertions, overflow checks | strip | panic |
|---|---|---|---|---|---|---|
| component, prototype (what was measured) | s | off | 16 | on | symbols | abort (wasm default) |
| component, release | s | off | 16 | off | symbols | abort |
| engines, release | s | thin | 16 | off | symbols | abort |

Also: `-Z share-generics=yes` for `wasm32-wasip2`, `trim-paths=object`; a release component gets `wasm-opt -Oz` per core after transpile.

## What release brings (estimates, not measured)
- Component: compiler settings are the same as today except assertions and overflow checks, so expect **5–10 %** from those and **10–20 %** from `wasm-opt -Oz`: roughly 125–150 MB instead of 168 MiB of code. It will not become small.
- Engines: stripping the names alone removes 21 MB of 44 MB; thin LTO reduces the code further.

## Memory and time on a 16 GB machine
- Measured (prototype, same link settings): 638 units in **44 min** (run `wYRxddh`), 425 units with 859 reused in 35 min; peak resident of the compilers 3.1 GiB summed, largest units `draw-member-decode` 3.6 GB and the component's `cdylib` link 3.4 GB. It fits, one component at a time.
- A release build reuses nothing from prototype (other profile), so count on **about 45–60 min** for the component, plus `wasm-opt` on a ~190 MB module (not measured; several GB of memory is to be expected) and the three engines.
- LTO for the component is not recommended on 16 GB: it is off on purpose, and thin LTO would not merge copies of different types.
- **Fleet:** not shown to work today. Test runs this night found no ready worker and no published cut; no release component build has been offloaded that I can see. Plan it on this machine.

## The three most effective measures
1. **Ship the release profile.** Automatic: names gone from the engines (−21 MB download), assertions off, `wasm-opt -Oz` on the component.
2. **Add binaryen's `--merge-similar-functions` to the component's `wasm-opt` run** (`-Oz` alone only drops byte-identical copies). It targets exactly the 129.7 MB of same-shape copies; that is the upper bound, the real gain depends on how many differ only in constants. Cheap to try on the existing wasm: one tool run, no compiler. Also serve the files compressed; same-shape copies compress well.
3. **Make the value and job machinery generic only in a thin shell** (retirement, retained clone, native receive: table- or `dyn`-driven core, per-type layout data). This is the structural fix for the 27 MB + 5 MB attributable and much of the unattributed derive output; framework work, days not hours.

Next candidates: one shared font/SVG stack for the three engines; load import formats (pdf, dwg) as a second component on first use.

## How to measure better
One release or prototype component build with the name section kept (`strip=none` for that build only) gives exact per-crate sizes and settles the stdio share.

## The trial of `--merge-similar-functions` (not run yet)

Run when the page is up and at least 10 GB are free; nothing else heavy beside it. The input is read only, the output goes to the ticket.

```sh
W=.cache/b/d/m/j/2284918eb79014cc363f/node_modules/binaryen/bin/wasm-opt   # binaryen version 130, the one the release uses
IN=".cache/b/p/m/c/3cedd06ac45fc7a57c12f7d8a3c4e30e0fd23966ec806439f1d99d2c8c7e0dc8/browser/prototype/modules/🖍️draw/semio_hub_draw_component.core.wasm"
OUT="$T/🗑️generated/wasm-merge"; mkdir -p "$OUT"
F="--strip-debug --strip-producers --enable-bulk-memory --enable-bulk-memory-opt --enable-call-indirect-overlong --enable-extended-const --enable-multivalue --enable-mutable-globals --enable-nontrapping-float-to-int --enable-reference-types --enable-sign-ext"
/usr/bin/time -l "$W" "$IN" -Oz --low-memory-unused $F -o "$OUT/oz.wasm"
/usr/bin/time -l "$W" "$OUT/oz.wasm" --merge-similar-functions --duplicate-function-elimination $F -o "$OUT/oz-merged.wasm"
gzip -9 -c "$OUT/oz.wasm" | wc -c; gzip -9 -c "$OUT/oz-merged.wasm" | wc -c
```

Expectation (not measured): 4–10 GB peak memory and 10–40 min for `-Oz` on 193 MB, a few minutes for the merge pass. The core is 8 MB under the optimiser's own bound (`maximumOptimizedCoreBytes` 192 MiB); if the release core is larger, the release stage does not optimise it, which has to be checked in its log.

Compare before anything ships: put `oz-merged.wasm` in place of the core in a **copy** of a staged release (its name is content-hashed, so restage with `🏷️release` rather than renaming by hand), then `zsh "$T/🚢️static-site/check.sh" <copy> all`, which walks the journeys in EN and DE; also compare time to first drawing with `serve.mjs`'s `/__measure` page, since merged functions add an indirection. A walk that passes on `oz.wasm` and fails on `oz-merged.wasm` rejects the flag.

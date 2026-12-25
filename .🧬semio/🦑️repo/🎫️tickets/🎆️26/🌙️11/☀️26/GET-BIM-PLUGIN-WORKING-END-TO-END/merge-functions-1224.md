# 🧬️ Merging equal functions of the component core (1223f)

## Result
| | original | merged | change |
|---|---|---|---|
| functions (imports included) | 662,952 | 495,733 | −167,219 (25 % of the 662,877 defined) |
| core bytes | 217,984,516 | 194,127,316 | −23,857,200 (−10.9 %) |
| gzip payload (framework's `compressBrowserCore`) | 35,313,342 | 33,136,121 | −2,177,221 (−6.2 %) |

Tool run: 1.43 s wall, peak footprint 751 MB (`/usr/bin/time -l`; `top` samples 502 MB), load 3.8, 16 GB Mac. Merged core: `WebAssembly.validate` true in JavaScriptCore (bun) and V8 13.6 (node).
Not measured: compile and startup time in the browser, run time. Not run: the merged site in any browser.

## Is it safe for us
| Subject | Finding (read in `dfe.rs`, the core's sections and the generated binding) |
|---|---|
| Equality | Same type index and same bytes apart from function immediates (`call`, `return_call`, `ref.func`), refined until callees are in equal classes. Imports are never merged. Our copy also compares every merged function byte for byte with its representative after renumbering (167,219 verified), so no hash is trusted. |
| Tables, `call_indirect` | Element segments keep their positions; only the function index in a slot changes. Function pointers (table indices, also in data and vtables) stay distinct. `call_indirect` checks the type, which is equal. |
| Exports | Remapped. 33 `[callback][async-lift]` exports now share one function (none did before). The binding wraps each with `WebAssembly.promising`, one wrapper per name, so nothing sees the shared identity. A host using the raw exports as map keys would. |
| Start, globals | Remapped. Our core has no start section. |
| Names | The core has no name section and no DWARF (only `producers`). Our copy refuses a module that has name, linking, reloc, debug or source-map sections, or a table initializer. |
| Stack depth | Unchanged: references are redirected, no thunk or frame is added. |
| Panic messages | Unchanged: different message or location constants give different bytes. |
| Trap position | `wasm-function[N]:0xOFF` is a position in the merged core and names the class, not the caller's original function. `merge-map.tsv` (new index, old indices) is written beside the site. |
| Symbolising | `browser-acceptance/symbols.py` matches bodies with 5-byte padded call immediates; the merge writes minimal ones. Map the index through `merge-map.tsv` and run it on the original core (kept in the component file). Byte offsets inside a function do not carry over. |
| Speed risk | Merged call sites share V8 feedback; not measured. |

## In the site chain
`site/component.sh` now calls `site/merge-core.sh` after the transpile: builds `site/merge-functions.rs` (cached in `~/.frz/bim-merge`), runs the law, merges, validates, replaces the core.
Law: `site/merge-functions.test.ts` with `merge-functions.wat` (3 pass): binaryen assembles and validates, the engine runs original and merged: every export, table slot, trap, the start function and memory answer the same; only equal functions merge (8 pairs, mutual recursion included).
The law runs on the fixture. On the real component the byte comparison above is the proof; a component-level comparison is the browser acceptance.

## Build for the acceptance
`~/.frz/site-1223f-merged/deploy` (first visit 35.6 MB on the wire, per `finish.mjs`). The served `~/.frz/site-1223e` was not touched.

```bash
python3 -m http.server <port> --bind 127.0.0.1 --directory "$HOME/.frz/site-1223f-merged/deploy"
```

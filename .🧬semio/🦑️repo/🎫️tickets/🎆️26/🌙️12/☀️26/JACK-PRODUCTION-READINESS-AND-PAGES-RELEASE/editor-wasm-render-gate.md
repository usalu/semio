# Jack editor render UTF-8 release gate

The fresh, owned editor WebAssembly at SHA-256 `9517b01ae6f1634db56ea8d7cd2a242c6ad83b0d4ddae102d552be90aa931d46` traps in `renderFrame` after the published Canvas runtime fonts and icon pack initialize and an ASCII frame succeeds. The test text is `RETURN café`. These are observed calls through the shipped Wasm JavaScript binding.

| Render input | Failing Repo run |
| --- | --- |
| Diagnostic ending inside the UTF-8 encoding of `é` | `20261228T053624087Z-46691-0jw2xn` |
| Zero-width diagnostic at the valid boundary before `é` | `20261228T053704442Z-48620-bi36z8` |
| Placeholder offset inside the encoding of `é` | `20261228T053623877Z-46688-2i5qs6` |
| Selection occurrence ending inside the encoding of `é` | `20261228T053623946Z-46690-ooy7bn` |
| Semantic token starting inside the encoding of `é` | `20261228T053724153Z-49472-z3ehw5` |

The zero-width diagnostic is a valid input. The editor widens its end by one byte and then requests shaped world coordinates. Canvas's prefix-mapping fallback slices at the invalid byte before retreating, and the WASI target repeats that operation. Canvas markup also slices semantic color ranges at unchecked boundaries. The public rendering failure is independent of the earlier six selection, navigation and editing traps.

The prior live landing continuation `20261228T052747352Z-24175-mhxs5u` was interrupted after rechecking that no staging or landing had begun. The preview and native jobs remain independently owned and active. The valid landing candidate must cover both groups and the final owned editor Wasm must pass all eleven reproductions. [Earlier editor gate](editor-wasm-unicode.md)

The same published package and fonts also prove a pointer-hit performance issue. The far-right probe selected the exact final token at each length. At 160, 320 and 640 ASCII characters, first-hit times were 43.64, 55.77 and 169.25 ms. The three repeated hits per length took 1.36–1.81, 4.41–4.44 and 14.79–14.96 ms, respectively. Repo run `20261228T053809800Z-51387-0v1lmb` passed the semantic assertions. These are isolated API observations under the recorded local load. The React TextEditor calls this API on double-click and context selection. [Pointer path and layout audit](editor-hit-geometry-audit.md)

The live preview TypeScript gate still waits for 7,390 MB. Its exact emitted workspace configuration names one staged LSP script and has no rewritten paths. The current estimator history for both general and small selections includes earlier peaks over 5,900 MB. A supported-capacity diagnostic using the same staged input and a separate incremental output is queued. It can provide resource and compiler evidence, while normal Repo landing still owns its full gate. [Landing gate audit](jn-typecheck-gate-audit.md)

The Canvas repair is staged as `lq` with both label target branches and text painters covered. The independent SQLite and Ajv fixture suite passed 16 assertions in Repo `20261228T054055326Z-59554-f0od3u`. Combined release stage `lr` binds the final Canvas files and the previously checked editor and site fixes. Its manifest SHA-256 is `a939e5d0a358b681621e9890eb66ac2f833099e0d1e40259608be1be79d1cb47`, with 78 staged files and five deletions, and maximum stage path 249 UTF-16 units. The new full managed overlay run `20261228T054114542Z-60577-uz31ws` is live and waiting on the pool holders for the cancellation and editor-native runs.

New continuation `20261228T054213263Z-63222-whi22x` first requires the exact aggregate overlay and native editor results. It then runs the named Canvas native UTF-8 laws, waits for the current lock and preview landings, verifies the final working tree, and runs the normal Surface, Editor, NodeGraph and Flow release producers. All four depend on Canvas. The editor acceptance step checks the eleven interaction and rendering reproductions against one newly published digest. This continuation holds none of the source overlays while waiting. [Canvas stage](canvas-utf8-shaping-stage.md) [Wasm dependency chains](canvas-wasm-dependents-audit.md)

An additional viewport-sized pointer probe sent pointer down at x=720 inside an 800-pixel viewport. It reached byte 144 consistently. With an uncached 160-character line the first pointer down took 35.46 ms. Later runs reused many identical shaping prefixes and took about 3–4 ms for the first hit on 320- and 640-character lines. This confirms a slow cold pointer path within a normal viewport as well as the larger far-right synthetic case. Repo `20261228T054027673Z-58354-nbpjz6` passed the caret and collapsed-selection assertions.

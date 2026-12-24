# Energy Production Readiness Plan — 2026-12-23

Based on six code-reading audits made today. Nothing listed as a finding was confirmed by a run unless stated. This replaces `energy-current-requirement-audit.md` of 2026-10-21 where the two differ.

## Confirmed In Source

| Area | State today |
| --- | --- |
| Weather | A linked EPW file is resolved and used. Without a link the run silently uses synthetic weather. No picker or preview. |
| Run settings | Run period, timesteps and warmup only. No outdated marker on results. |
| Results | Surface colours and three meter totals. Hourly series, peaks and summaries are computed and not published. |
| Wrong figures | EUI covers electricity only. Annual cost is hard-coded as `kWh * 0.1 * 12`. |
| Authoring | Dedicated create and delete controls for zones and surfaces only. No libraries, no model-level validation shown. New ids can collide across collections. |
| 3D window | Picking and hovering only. |
| Formats | IDF, zip and JSON registered. No epJSON registration found. No gbXML import. |
| Building systems | Ideal loads are real. Air loops, sizing inputs, output variables, solar thermal and others have no effect; hot water, refrigeration, water, pumps, fans and coils use placeholder constants. |
| Validation | Recorded native annual comparisons for BESTEST 600, 900, 600FF and 900FF only. |
| Engine tests | Five test builds do not compile. |
| Browser | The old start scripts point at missing targets; no launch entry. |

## Workstreams

| Owner | Scope | Report |
| --- | --- | --- |
| Weather | Explicit weather, picker, preview, design days, outdated marker | `weather-run-settings.md` |
| Authoring | Ids, every collection editable, libraries, validation, accessibility | `model-authoring.md` |
| 3D editing | Draw zones and windows, move, snap, adjacency, keyboard | `direct-3d-editing.md` |
| Results | Correct figures, series, results window, comparison, export | `results-window.md` |
| Formats | epJSON, gbXML import, loss reporting, BIM to EnergyPlus | `import-export.md` |
| Engine validation | Test repair, all BESTEST cases, model validation, speed | `engine-validation.md` |
| Building systems | Honoured-content declaration, then real systems | `hvac-wiring.md` |
| Browser | Repeatable build, launch entry, acceptance test, measurements | `browser-route.md` |

## Rules Between Workstreams

- `🎮️commands`, `🧮️reduce-and-helpers`, `🖥️editor-impl` and `🔍️pipeline` are shared: re-read before each edit, change only your own lines.
- One id allocator, owned by authoring. One honoured-content declaration, owned by building systems.
- One heavy build per agent. This Mac has 16 GB and also runs the BIM builds.
- No tolerance is loosened to make a comparison pass.
- No control is shown that has no effect.

## Finished When

1. The energy workspace compiles for native and `wasm32-wasip2`, tests included.
2. Every BESTEST case has a recorded native result, and failures are fixed or reported with numbers.
3. A run tells the user about every modelled item it ignored or approximated.
4. The browser acceptance test passes on a build containing all workstreams.
5. Start, edit and annual simulation times are measured and recorded.

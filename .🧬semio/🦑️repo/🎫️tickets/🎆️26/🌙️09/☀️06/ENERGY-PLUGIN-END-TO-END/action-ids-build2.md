# Dead actions in the first site (energy-engine, reading only)

Tree `~/.l/3f08/c/9d498d913975` (build 2), interface source `~/.frz/energy-site/src`.

**Hits: none**, both ways.

| Check | Result |
| --- | --- |
| The 18 undefined action ids (constant, kebab, camel and Pascal forms) in the 1622 mounted Rust files, energy data and help files, component descriptor, interface source, acceptance | no use; the only match is the framework's own `viewPlan` label |
| Feature words in English and German in mounted Rust | only two weather texts, both about mounted features ("Import EPW file…" uses `openArtifactFile`) |
| Action constants offered by mounted code | all parsed by `command_from_action` or the framework; `IMPORT_WEATHER_FILE_ACTION_ID` is defined, unparsed and unused |
| Actions listed in the committed descriptor | native mutations are all named in mounted Rust; the other 46 unbridged ids are framework actions |
| Acceptance scenarios of unmounted waves (92, 92b, 93, 98b, 98c, station summary in 90) | their feature probes are `pending`, not `check` |

## One condition: the committed descriptor is stale

`🌎️hub/🧩️compositions/🔋️energy/🧩️component/🔣️.json` and `🛂️.descriptor.semio` date from 12-20. The descriptor lacks 23 actions the code handles: add-window, create-entity, delete-entity, discard-results-runs, draw-zone, export-model, export-results, export-surface-results, gesture-cancel, gesture-commit, gesture-point, insert-library-item, keep-results-run, match-zones, move-corner, move-selection, set-draw-height, set-entity-field, set-results-view, set-window-ratio, worldPointerDown, worldPointerMove, worldPointerUp. `browser-status.md` already plans `repo run workspace:components -- describe energy` after the build; the sealed site must carry that regenerated descriptor.

Not checked: behaviour in a browser; that a named native mutation is also handled.

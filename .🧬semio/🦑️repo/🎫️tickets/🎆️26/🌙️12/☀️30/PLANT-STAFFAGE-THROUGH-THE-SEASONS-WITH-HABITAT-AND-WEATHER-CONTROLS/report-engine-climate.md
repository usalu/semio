# 🌍️ Report engine-climate

## What (paths under `S`)
- `🧬️schema/🌍️climate/🔣️.json`, `🧬️schema/🌱️habitat/🔣️.json` (`$id` without `/v1`, as the style schema, so `semio.staffage/v2` refs resolve).
- `🔨️modules/🌍️climate`, `🔨️modules/🌸️phenology` (+ `🌍️suitability`, `🩺️check`), exports in the library barrel.
- Tests `🧪️tests/🌦️daily-climate`, `🧪️tests/🌸️phenology` with fixtures (+ `🧫️fixtures/🌍️climate` test stations), 5 oracle rows, `🧪️tests/🧰️support/suncalc.d.ts`.

## API notes
- `environmentOf(conditions, normals)`: the normals are a parameter (modules read no files). `solarWM2` is normal to the sun.
- `DayClimate.soilMm` feeds `rain`/`drought` triggers and the lower rain limit; watered or sheltered = 100 mm a day.
- `Suitability.plantingDays` is computed on first read. The type is `HabitatSuitability` (`Suitability` is taken by print suitability).
- Chill days: Utah-model weights on the daily mean (`CHILL_BANDS`).

## Proof
- Habitat check: 67 pass, 0 fail, no plant without observations.
- 10 adapter scenarios pass (run with `scripts/engine-climate/run-adapters.mjs`, a local stand-in for the repo test runner, which was not used); both python oracles pass; `tsc` reports no error in the new files (one unrelated error in the framework warden).
- Per call: climateAt 0.08 ms, dailyClimate 0.12 ms, yearOf 0.25 ms, suitabilityOf 0.0007 ms (machine under load).

## Chilling needs restored (days)
| plant | days | basis |
|---|---|---|
| fig | 6 | 100–200 h, msu-chill-hours (read), h/24 |
| grapevine | 15 | 100–600 h, msu-chill-hours (read), h/24 |
| hydrangea | 42 | 1000 h, krug-fischer-2023 (read), h/24 |
| plane 25, willow 25, locust 30, honey locust 30, sweetgum 30, poplar 40, tulip tree 40, ginkgo 45 | | estimate: the plant's own calendar chill trigger |
| hawthorn 35, saucer magnolia 30, shrub rose 20, wisteria 30 | | estimate |

The eight botany-2 species plus the other deciduous plants at 0. No readable page gave a number for the estimated ones (403 or none found); no citation was added for them. Hours/24 is a rough conversion.

## Edits in habitat files
- Station ids `frankfurt` → `frankfurt-am-main`, `london-heathrow` → `london`.
- Observations added with wide windows: honey locust (UConn "late to leaf out", Utah "September"; the days are derived), london plane (NCSU "spring", "fall"), agave (PFAF, RHS; seasonal words only). These are weak checks.
- Calendar sums raised: sweetgum (bud swell 190, leaf-out 220 K), tulip tree (90, 100, flowering 520 K). `scripts/botany-*` generators would overwrite these edits; do not rerun them.

## Open
- Marseille is now `marginal` for tulip tree, sweetgum, hydrangea, saucer magnolia (no chill reason).
- Evergreens with `chillDays` 0 were left.

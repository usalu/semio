# 🌴️ Report tropics: years without seasons, judged limits, mechanical scan

Paths under `S` = `🎓️teaching/🏛️architecture/🧍️staffage`.

## 1. Phenology engine (`S/🔨️modules/🌸️phenology/🟦️.ts`, rules in its docstring)

- The shown year is periodic. A calendar that does not close (grows continuously, several flushes, crops sown again) shows whole cycles of its own, stretched or squeezed to the year.
- New required habitat field `steady` (schema, twin, check, all 67 files): the leafed, growing look shown where nothing turns the calendar.
- Stuck on a winter signal (chill, cold, short days, cool week, drought): `steady`. Stuck on warmth, or too cold for a summer: first stage. Stuck on rain or long days: it waits where it is.
- Leaf-shedding plant in a winterless place whose calendar does not close or rests over half the year: `steady`. Apple, cherry and oak in the wet tropics are leafed all year, `unsuitable`, with reasons.
- A stage lasts at least 5 days. `day-length below` now also needs shortening days (southern-highland trees turned autumn in spring). Plants that shed leaves show their first stage below a daily mean of 0 °C.
- `PlantYear.stuck` is still reported; `stages` now holds what is seen. So a `thrives` with `stuck` is a plant that grows on evenly, and the UI text `season.stuck` still fits.
- Calendar edits: day-length condition on the bud break of weeping willow, birch, saucer magnolia, lombardy poplar and alder; birch `fruit-ripe` latest 110 → 60 days; larch flowering warmth 90 → 80 K·d.

## 2. Judged limits

| plant | change | basis |
|---|---|---|
| common-ash | warmest month max 31.5 → 29.5; Tehran row `grows` → `edge` | the Tehran page (opened) says nothing on irrigation or heat |
| apple-tree | -40 °C kept, reference added | [UAF Extension](https://www.uaf.edu/ces/publications/database/gardening/growing-tree-fruits.php): Fairbanks is zone 1-2 and lists apple varieties for it |
| multi-stem-birch | -53.9 °C kept | native range to Sakha (existing reference); no further page opened |
| scots-pine | -45.6 → -53.9 °C; new row Yakutsk `grows` | [AGRIS](https://agris.fao.org/search/en/records/65dffa390f3e94b9e5de435f): needles studied on pines growing in Central Yakutia |
| japanese-cherry | chill 60 → 0, coldest month max 14 → 12.5; Sydney `marginal` (winter-warm), new row `edge` | [ALA](https://biocache.ala.org.au/ws/occurrences/search?q=taxa:%22Prunus+serrulata%22&lat=-33.87&lon=151.0&radius=100&pageSize=20): 33 records around Sydney |
| miscanthus-grass | coldest month max 14 → 19; new row Hong Kong `grows` | [GRIN-Global](https://apg.pir.sa.gov.au/gringlobal/taxon/taxonomydetail?id=24493): native incl. Hong Kong |
| pampas-grass | coldest month max 14 → 19; new row Porto Alegre `grows` | [Wikipedia](https://en.wikipedia.org/wiki/Cortaderia_selloana): native incl. Brazil |

Cherry caveat: no page I could open names *Prunus serrulata* flowering at Auburn. The council and Time Out pages name no species, a search summary says the trees there are mainly *P. × blireana* (a plum hybrid), and Burke's Backyard refused the fetch (403). The ALA records show presence, not flowering.

## 3. Scan (67 plants × 311 stations, `scripts/tropics/scan.ts`)

| finding | before | after |
|---|---|---|
| stage shorter than 2 days | 993 | 0 |
| jump from 31 December to 1 January | 932 | 0 |
| two cycles a year with a winter | 15 | 0 |
| deciduous full leaf with a monthly mean below 0 °C (mid-month day) | 116 | 0 |
| flowering in the coldest month | 100 | 23 |
| native point rated unsuitable | 116 | 109 |

- The 23 left are mostly black alder flowering in midwinter in mild places, which is its biology.
- Native-but-unsuitable left: alpine summits and deserts inside coarse region rings, and limits that hold (no water, too hot). Miscanthus lowland tropics outside Hong Kong stay `winter-warm` where the coldest month exceeds 19 °C.

## 4. Reason codes
`REASON_CODES` and `REASON_TITLES` (en, de) in `🌍️suitability`, exported by the library barrel. The UI needs no list of its own.

## Proof
- Habitat check: 67 pass, 0 fail. Habitat places: 757 rows agree (numpy/scipy/shapely).
- Adapters of phenology (new scenario `seasonless`, numpy oracle), habitat-places, daily-climate and season pass, via `scripts/engine-climate/run-adapters.mjs` (not the repo test runner).
- `yearOf`: median 0.24 ms, p90 under 0.75 ms (load average about 40). The test's 2 ms mean failed once at a load of about 70 and passed three reruns.
- Types: `tsc` itself was killed by SIGTERM after ~35 s on each try (sender unknown). `scripts/tropics/typecheck.mjs` (TypeScript API, rooted at the phenology files, their tests, the export CLI and the barrel) reports 2 errors, both outside this work: `🧊️volume/🥽️posed/🟦️.ts:5` and the framework warden `🔁️loop/🟦️.ts:683`. It does not cover the React target.

## Open
- Maize and sunflower in the wet tropics show a long bare stubble field: their sowing waits on a day-length or a 150-day fallback, not on rain.
- The React timeline was not looked at with the new years.

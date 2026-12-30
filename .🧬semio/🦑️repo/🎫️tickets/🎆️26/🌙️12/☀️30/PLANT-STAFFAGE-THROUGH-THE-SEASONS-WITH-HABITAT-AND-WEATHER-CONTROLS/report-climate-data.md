# 🌍️ Climate data

## What
- `🗂️catalog/🌍️climate/🔣️.json`: 311 stations, all `source: "authored-estimate"` (0 `measured`, 0 `literature`).
  - 64: daily min, max and precipitation (some also humidity, sunshine, extreme minimum) read from the climate table of an opened Wikipedia page; reference `page-<id>` with that URL. Wind is always estimated; cloud is partly derived from sunshine hours.
  - 247: recalled by the author, no page opened; reference `authored-recall`.
- `🗂️catalog/🗺️world/🔣️.json`: hand-authored outline (land rings and lakes, about 2500 points, below the asked 3000–5000), 2.5° elevation grid interpolated from hand-authored control points (`scripts/climate-data/world/relief.txt`). No land outline was found in the repository or on this machine.
- Rebuild: `scripts/climate-data/build_climate.py`, `build_world.py`; proof: `.venv/bin/python check.py`.

## Proof
- jsonschema: 0 errors for both files. min < max in every month, extreme minimum below the coldest monthly minimum, unique ids, closest two stations 34 km.
- Coverage: every land cell between 56°S and 70°N (Greenland ice excluded) is within 1000 km of a station except Kerguelen. All land: 94.5 %.
- World: 60 sea points in water; 311 of 311 stations on land within 0.3° (one map pixel; coastal cities can fall just outside the schematic coast).
- Elevation: 53 stations on plains and plateaus, median deviation 116 m, one over 500 m (Calgary, cell includes the Rockies). 63 known plateaus and basins: median 60 m, one over 500 m (Alps cell 1460 m against 2000 m).
- Habitat check (`🔨️modules/🌸️phenology/🩺️check`), run after the id renames: 67 plants pass, 0 fail.

## Second source: 30 stations, recalled against read page (360 months each)
| value | mean absolute | bias | 95 % | max |
| --- | --- | --- | --- | --- |
| daily min (K) | 0.62 | −0.35 | 1.7 | 3.5 |
| daily max (K) | 0.48 | −0.32 | 1.3 | 2.5 |
| precipitation (mm/month) | 4.5 | +0.8 | 16 | 53 |

The read values were adopted. Largest: Prague (min 3.2 K, the page's station is evidently warmer than the airport coordinates kept here), Cusco 1.4 K, Ulaanbaatar 1.4 K, Quito 1.3 K. This is the expected error of the 247 recalled stations; Sapporo agreed exactly. Per station: `🗑️generated/climate-data/deviations.json`.

## Ids
`frankfurt-am-main`, `zurich`, `rome`, `london`, `marrakesh`, `seville`, `shanghai`. Habitat observations were renamed to these (126 entries).

## Open
- 247 stations still need reading from a page.
- Where a page was read, only the fields named above are checked; Prague coordinates should move to the page's station.
- The world outline could be denser. No repository test consumes the world proof points yet.

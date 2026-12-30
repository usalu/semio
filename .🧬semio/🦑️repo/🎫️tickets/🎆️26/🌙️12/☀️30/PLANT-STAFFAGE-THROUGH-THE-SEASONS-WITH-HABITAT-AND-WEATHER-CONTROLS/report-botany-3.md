# 🌱️ Report botany-3

## What
Habitat files (`S/🗂️catalog/🌳️vegetation/<asset>/🌱️habitat/🔣️.json`) for apple-tree, crab-apple, saucer-magnolia, hawthorn, rowan, common-lilac, hydrangea, rhododendron, shrub-rose, wisteria-pergola, grapevine-row. Generators: `T/scripts/botany-3/{kit,rosaceae,shrubs,climbers,evidence}.py`.

## Proof
- `node 🔨️modules/🌸️phenology/🩺️check/🟦️.ts --asset <the 11>`: 11 pass, 0 fail (ajv schema, semantic rules, every observation through the engine).
- `rings.py` (shapely): 70 rings, 0 invalid, every native ring 12 to 60 points.
- `south.mjs`: Sydney and Christchurch run the calendars half a year shifted (apple flowering day 230 / 298).

## Evidence: limits (hardiness)
| Asset | Value °C (zone) | URL read | Page says |
|---|---|---|---|
| apple-tree | -34.4 (Z4) | https://plants.ces.ncsu.edu/plants/malus-domestica/ | zones 4a-9b |
| crab-apple | -34.4 (Z4) | https://plants.ces.ncsu.edu/plants/malus-sylvestris/ | zones 4a-8b |
| saucer-magnolia | -34.4 (Z4) | https://plants.ces.ncsu.edu/plants/magnolia-x-soulangeana/ | zones 4a-9b |
| hawthorn | -34.4 (Z4) | https://plantdatabase.uconn.edu/detail.php?pid=149 | zone 4 |
| rowan | -40 (Z3) | https://plants.ces.ncsu.edu/plants/sorbus-aucuparia/ | zones 3a-7b |
| common-lilac | -40 (Z3) | https://plants.ces.ncsu.edu/plants/syringa-vulgaris/ | zones 3a-7a |
| hydrangea | -23.3 (Z6) | https://plants.ces.ncsu.edu/plants/hydrangea-macrophylla/ | zones 6a-11b |
| rhododendron | -23.3 (Z6) | https://plants.ces.ncsu.edu/plants/rhododendron-ponticum/ | zones 6a-9b |
| shrub-rose | -28.9 (Z5) | https://www.chicagobotanic.org/plantcollections/plantfinder/rosa_meipeporia--landscape_rose | zones 5-9, one cultivar |
| wisteria-pergola | -28.9 (Z5) | https://plants.ces.ncsu.edu/plants/wisteria-sinensis/ | zones 5a-8b |
| grapevine-row | -23.3 (Z6) | https://plants.ces.ncsu.edu/plants/vitis-vinifera/ | zones 6a-10b |

## Evidence: observations (day of year)
| Asset: observation | Window | URL read | Page says |
|---|---|---|---|
| apple: flowering Frankfurt, Berlin | 102-130 | https://dwdbib.dwd.de/retrosammlung/download/pdf/712970 | Germany 1991-2020 apple bloom 26 April (116); ±14 is mine |
| apple: fruit-ripe Frankfurt | 213-304 | NCSU malus-domestica | ripens summer and fall, September and October cultivars (North Carolina) |
| crab: flowering Frankfurt, Berlin, Stockholm | 121-181 | https://en.wikipedia.org/wiki/Malus_sylvestris | May to June |
| crab: fruit-ripe Frankfurt | 244-334 | NCSU malus-sylvestris | fall |
| magnolia: flowering Frankfurt, Berlin | 91-151 | https://de.wikipedia.org/wiki/Tulpen-Magnolie | April to May |
| magnolia: fruit-ripe Frankfurt | 244-334 | NCSU magnolia-x-soulangeana | fall |
| hawthorn: flowering Frankfurt, Berlin, Stockholm | 121-161 | https://en.wikipedia.org/wiki/Crataegus_monogyna | May to early June |
| hawthorn: fruit-ripe Frankfurt | 244-273 | UConn | ripens September |
| rowan: flowering Frankfurt | 112-132 | https://uni-giessen.de/resolveuid/7dc0949f389140cc84053777f40eb960 | Hesse below 200 m, 1991-2010: day 122 (3 stations); ±10 is mine |
| rowan: fruit-ripe Frankfurt | 209-229 | same | day 219 (3 stations); ±10 is mine |
| rowan: leaf-out / flowering Oslo | 121-151 / 121-181 | https://en.wikipedia.org/wiki/Sorbus_aucuparia | foliage May; flowers May to June |
| lilac: flowering Frankfurt, Berlin; fruit-ripe Frankfurt | 91-151; 244-304 | https://de.wikipedia.org/wiki/Gemeiner_Flieder | April to May; fruit from September |
| hydrangea: flowering Frankfurt, Berlin | 152-243 | NCSU hydrangea-macrophylla | late spring and summer |
| rhododendron: flowering Frankfurt, Berlin, Edinburgh | 121-181 | https://cdn.forestresearch.gov.uk/2006/08/fcpg017.pdf | May-June (Britain) |
| rose: flowering Frankfurt, Berlin; repeat Frankfurt | 121-181; 182-243 | Chicago Botanic | May-June; July-August (one cultivar) |
| wisteria: flowering Frankfurt, Berlin; pods Frankfurt | 105-151; 182-243 | https://de.wikipedia.org/wiki/Chinesischer_Blauregen | from mid-April; fruit ripe July-August |
| vine: bud-burst Frankfurt | 102-122 | https://rp-darmstadt.hessen.de/sites/rp-darmstadt.hessen.de/files/2026-03/rebschutz-broschuere-integrierter_weinbau_2026.pdf | Rheingau 1991-2020: 22 April (17 April was 5 days early) |
| vine: flowering Frankfurt | 150-170 | same | Riesling 3 June 2025, 6 days early, so mean about 9 June |
| vine: fruit-ripe Frankfurt | 258-288 | same | mean harvest start 30 September |

## Evidence: native ranges
| Asset | Source read | Comparison |
|---|---|---|
| crab-apple | en.wikipedia Malus_sylvestris: Europe without extreme north and south, Anatolia, South Caucasus | two rings match |
| hawthorn | en.wikipedia Crataegus_monogyna: Europe, NW Africa, W Asia | one ring matches |
| rowan | en.wikipedia Sorbus_aucuparia: Europe, Iceland, Caucasus, N Russia, Siberia, N China; not S Spain, S Greece | four rings; Madeira not drawn |
| common-lilac | de.wikipedia Gemeiner_Flieder (central Albania to northern Romania), en.wikipedia | ring matches |
| hydrangea | en.wikipedia: endemic to Japan, coasts from Honshu southward | ring covers central Honshu coast only: narrower than the page |
| rhododendron | Trees and Shrubs Online, de.wikipedia: Pontic mountains, W Caucasus, Strandja, Lebanon, SW Iberia | rings match |
| wisteria | en/de.wikipedia: Guangxi, Guizhou, Hebei, Henan, Hubei, Shaanxi, Yunnan | ring encloses these, and more of eastern China |

## Recalled or authored (no page read)
- All `warmthK`, `chillDays`, `warmestMonthC`, `precipitationMm`, `limitC`; all `site` values; planting windows and depths.
- All calendar thresholds (base temperatures, sums, day lengths): tuned so the engine meets the windows. Stage descriptions and sizes.
- All cultivated and naturalised rings.
- Every file therefore says `source: authored-estimate`.

## Open points
- No autumn observation for hydrangea, rhododendron, shrub-rose: no readable date.
- Grapevine has no warmer or colder station: no Bordeaux or Zurich page could be read.
- General "flowers May to June" pages are applied to Berlin, Stockholm and Edinburgh; the pages do not name those towns.
- With normal weather apple, crab apple, rowan and lilac leaf out late in mild-winter places (Rome, Lisbon) only through a warmth fallback in `latest`; hydrangea is `marginal` in Frankfurt and Berlin on rain.

# 🔎️ Report verify-2

## What
The 22 habitat files of botany-2 and botany-6 checked against opened pages; written by `scripts/verify-2/apply.py` (idempotent, re-reads each file before writing, never touches `chillDays` or `chill` triggers). All 22 are `literature`; "literature" covers the rows below, not the values listed under "Recalled". Stage ids are unchanged. Observations another worker added meanwhile (london-plane-pollarded, honey-locust) are kept.

## Proof
`node 🔨️modules/🌸️phenology/🩺️check/🟦️.ts --asset <the 22>`: 22 pass, 0 fail (run after the last edit).

## URL keys
- N = https://plants.ces.ncsu.edu/plants/<slug>/ (NC State Extension)
- S = https://web.archive.org/web/2023/https://www.srs.fs.usda.gov/pubs/misc/ag_654/volume_2/<genus>/<species>.htm (Silvics; the live USDA sites answer 403)
- F = https://temperate.theferns.info/plant/<Genus>+<species>, f = https://tropical.theferns.info/viewtropical.php?id=<Genus>+<species> (mostly quoting FAO EcoCrop)
- others are given in full.

## Changed values
| asset | value | old → new | url | page says |
|---|---|---|---|---|
| black-locust | rain, limitC, pH | 400–1800 → 300–1800; −2 → −1; 5.0–8.2 → 4.5–8.2 | F Robinia+pseudoacacia | tolerates 300–1600 mm, young growth damaged at −1 °C, pH 4.5–8.2 |
| honey-locust | hardinessC | −40 → −34.4 | S gleditsia/triacanthos | hardy to −29…−34 °C in the north |
| honey-locust | rain, limitC, pH | 350–1700 → 500–1800; −2 → −1; 6.0–8.5 → 5.5–8.0 | F Gleditsia+triacanthos, S | tolerates 500–1800 mm (S: from 510), damaged at −1 °C, pH 5.5–8 |
| honey-locust | spacing | 8 → 12 m | https://plantdatabase.uconn.edu/detail.php?pid=194 (N: width 18–24 m) | cultivars 40 ft and wider |
| honey-locust | leaf length | 15–25 → 13–20 cm | N gleditsia-triacanthos | 5–8 in |
| sweetgum | limitC, spacing | −2 → −1; 9 → 12 m | F Liquidambar+styraciflua; N | damaged at −1 °C; width 40–50 ft |
| tulip-tree | elevation, flower | 1300 → 1370 m; 4–6 → 4–5 cm | S liriodendron/tulipifera | to 1370 m; flower 4–5 cm wide |
| multi-stem-birch | male catkins in flower | 5–8 → 3–6 cm | N betula-pendula | up to 2.5 in |
| black-alder | male catkins in flower | 6–12 → 5–12 cm | S alnus/glutinosa | 5–13 cm |
| lombardy-poplar | male catkins | 4–8 → 5–8 cm | https://www.minnesotaseasons.com/Plants/Lombardy_poplar.html | 2–3 in |
| weeping-willow | catkins; leaves | 3–6 → 3–5 cm; 8–12 → 5–10 cm | https://en.wikipedia.org/wiki/Salix_alba, N salix-alba | male catkins 4–5 cm; leaves 5–10 cm |
| hornbeam-hedge | elevation | 1000 → 1200 m | F Carpinus+betulus | up to 1000–1200 m |
| common-reed | rain, pH | 250–4000 → 300–2400; 4.8–8.5 → 4.8–8.2 | F Phragmites+australis | tolerates 300–2400 mm, pH 4.8–8.2 |
| miscanthus-grass | pH, spacing | 5.5–7.5 → 4.0–7.5; 1.0 → 1.5 m | F Miscanthus+sinensis; N | prefers 4–6, succeeds to 7.5; width 4–6 ft |
| pampas-grass | spacing | 3.0 → 2.0 m | N cortaderia-selloana | width 4–6.75 ft |
| bamboo-clump | leaf length | 8–15 → 8–18 cm | N phyllostachys-aureosulcata | 7 in leaves |
| ivy-on-trellis | berry size | 8–10 → 6–8 mm | https://en.wikipedia.org/wiki/Hedera_helix | 6–8 mm |
| potted-monstera | rain | 1500–5000 → 1000–2500 | f Monstera+deliciosa | tolerates 1000–2500 mm |
| snake-plant | limitC, pH | 7 → 10; 5.5–8.0 → 6.0–8.0 | https://journals.flvc.org/edis/article/download/118769/116695/174322 ; f Sansevieria+trifasciata, N | tropical foliage damaged below about 10 °C; pH 6–7, neutral to alkaline |

## Confirmed unchanged
- Hardiness (lower edge of the lowest zone, N): birch, poplar, willow 2; black locust, ginkgo 3; alder, plane, tulip, hornbeam, ivy 4; sweetgum, miscanthus, bamboo 5; pampas 6; monstera, fiddle-leaf fig, snake plant 10; maize 2; hosta (genus) 3. Common reed 4 (https://pfaf.org/user/Plant.aspx?LatinName=Phragmites+australis), sunflower 2 (same site, Helianthus+annuus; an annual).
- Monstera and fiddle-leaf fig limitC 10 °C (EDIS page above).
- Light and soil pH classes, flower and autumn colours, remaining leaf and fruit sizes: N species pages (plane balls also https://en.wikipedia.org/wiki/Platanus_%C3%97_hispanica).
- Climate ranges inside the envelope: robinia August mean 18–27 °C, tulip tree July 20.6–27.2 °C (S).
- Native ranges: botany-2 and botany-6 comparisons stand; the N "origin" lines agree for the species that have one.

## Observations added or narrowed
| asset | station, stage, days | url | page says |
|---|---|---|---|
| black-alder | frankfurt cones-ripe 244–290 | S alnus/glutinosa | ripe in September, seed falls from late September |
| london-plane | sarajevo bud-swell 66–105, leaf-out 92–129 | https://hrcak.srce.hr/file/415411 | dated phases, six sites, 2009–2020 |
| london-plane | new-york autumn-colour 274–304 | https://plantdatabase.uconn.edu/detail.php?pid=335 | fruits turn brown in October (Connecticut; fruit, not leaf, date) |
| lombardy-poplar | frankfurt flowering 74–120 (replaces 60–151) | https://www.lwf.bayern.de/mam/cms04/boden-klima/dateien/w52-01-schwarzpappel-populus-nigra-zur-biologie-bedrohten-baumart-1.pdf | late March to April |
| lombardy-poplar | frankfurt autumn-colour 244–334 | https://www.naturadb.de/pflanzen/populus-nigra-italica/ | yellow autumn colour (season only) |
| weeping-willow | chicago autumn-colour 244–334 | https://mortonarb.org/?p=3167 | season of interest early to mid fall, leaves yellow (season only) |
| black-locust | atlanta fruit-ripe 244–304 | S robinia/pseudoacacia | pods ripen September and October |
| honey-locust | chicago full-leaf 121–176 | S gleditsia/triacanthos | flowers 10 May (south) to 25 June (north) with leaves nearly grown |
| honey-locust | chicago autumn-colour 268–298 | https://mortonarb.org/blog/fall-color-report/ | 6 October: changes on honey locusts expected in the coming days |
| tulip-tree | atlanta autumn-colour 244–304 | N liriodendron-tulipifera | fruit September–October (fruit date) |
| sweetgum | frankfurt autumn-colour 244–304 | https://www.naturadb.de/pflanzen/liquidambar-styraciflua/ | colouring starts in early autumn |
| sunflower | frankfurt ripe-dry 244–304 | https://pfaf.org/user/Plant.aspx?LatinName=Helianthus+annuus | seeds ripen September–October |
| common-reed | zurich seed-ripe 213–304 | pfaf Phragmites+australis | seeds ripen August–October |
| miscanthus | frankfurt autumn-colour 244–304 | https://www.t-online.de/heim-garten/garten/id_59884446/diese-herbststauden-faerben-den-garten-bunt.html | colours in September |
| hosta | frankfurt autumn-yellow 244–304 | same | autumn-colouring perennials in September and October, hostas yellow |
| pampas-grass | frankfurt flowering 244–304 (replaces 152–334) | https://www.naturadb.de/pflanzen/cortaderia-selloana/ | plumes mostly September and October |
| bamboo-clump | frankfurt old-leaf-shed 60–151 | https://www.gardeningknowhow.com/garden-how-to/tools/yellowing-bamboo-leaves.htm | more leaf loss in spring |

Three non-chill triggers were moved so the calendar meets the new observations: black-locust fruit-ripe also needs a day shorter than 12.9 h (it began in June in Atlanta); sunflower ripe-dry 1400 → 1450 K; pampas flowering 950 → 1050 K.

## Sources disagreeing
- Alder hardiness: S says −54 °C, N zone 4 (−34 °C); kept −34.4.
- Tulip tree and sweetgum rain: native ranges start at 760 and 1020 mm (S), EcoCrop tolerates 800. Kept 600: the field means rain it lives on without watering, both are grown below the native minimum, and 760/800 made Frankfurt "marginal" and Marseille "unsuitable".
- Maize elevation: f says up to 2000 m in the tropics; kept 3300 (recalled highland maize).
- Bamboo native range: N north-eastern China, Wikipedia Zhejiang; ring unchanged.

## Recalled, no readable page
- `warmestMonthC` (all but the two S ranges above), `warmthK`, planting temperatures and depths, most trigger values.
- `precipitationMm` for birch, plane, poplar, willow, tulip tree, sweetgum, ginkgo, hornbeam, pampas, miscanthus, bamboo, hosta, ivy, fiddle-leaf fig, snake plant, and the upper or lower bound of others where the page's range lies inside ours.
- `limitC` not named above; most elevations and spacings; ginkgo catkin and hosta flower sizes.

## Open
- Poplar and willow autumn windows are whole-season; plane, tulip tree and alder autumn dates are fruit dates. No DWD, PEP725 or USA-NPN leaf-fall series was readable (USA-NPN answered 503).
- The European Atlas of Forest Tree Species was offline; POWO and FEIS answered 403.

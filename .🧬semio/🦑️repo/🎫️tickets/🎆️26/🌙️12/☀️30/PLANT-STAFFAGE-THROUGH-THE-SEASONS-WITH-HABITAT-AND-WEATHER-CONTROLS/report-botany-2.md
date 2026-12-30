# 🌱️ Report botany-2

## What
Habitat files for multi-stem-birch, black-alder, london-plane-pollarded, lombardy-poplar, weeping-willow, black-locust, honey-locust, tulip-tree, sweetgum, ginkgo, hornbeam-hedge. Generator and checks: `scripts/botany-2/` (`habitats.py`, `validate.py`: jsonschema and shapely, `check.mjs`).

## Proof
- `node 🔨️modules/🌸️phenology/🩺️check/🟦️.ts --asset …`: 11 pass, 0 fail.
- `validate.py`: 11 files, 0 errors (schema, simple rings of at most 60 points, stage and reference ids).
- Southern hemisphere (Christchurch, approximate normals) and a warm station (Rome) run through every stage.

## Observations and limits read in this work
| asset | observation or limit | value | url read | what the page says |
|---|---|---|---|---|
| birch | leaf-out, Frankfurt | 96–112 | L | Hessen below 200 m: 108 ± 3.8 (1961–90), 100 ± 4.3 (1991–2010) |
| birch | autumn colour, Frankfurt | 272–294 | L | below 200 m: 284 ± 5.4, 283 ± 11.1 |
| alder | flowering, Frankfurt | 51–85 | L | Hessen 73 ± 11.9 and 65 ± 14; below 200 m 64 and 59 ± 9.9 |
| alder | leaf-out, Frankfurt | 95–114 | L | 112 ± 2 and 100 ± 4.6 |
| black locust | flowering, Frankfurt | 134–155 | L | below 200 m: 151 ± 3.8, 140 ± 5.9 |
| black locust | flowering, Marseille | 91–181 | N robinia-pseudoacacia | flowers April to June (general, widened) |
| poplar | flowering, Frankfurt and Oslo | 60–151 | N populus-nigra | blooms in spring (season only) |
| willow | flowering, Frankfurt | 91–151 | N salix-alba | catkins April to May |
| tulip tree | flowering, Frankfurt and Marseille | 121–165 | N liriodendron-tulipifera | May to early June |
| sweetgum | leaf-out with flowers, Frankfurt and Marseille | 91–151 | N liquidambar-styraciflua | flowers April to May |
| ginkgo | budding, Tokyo | 90–142 | M | Japan-wide: mean day 104, stations 90 to 142 |
| ginkgo | leaf fall, Tokyo | 304–351 | M | Japan-wide: mean 330, stations 304 to 351 |
| hornbeam | leaf-out, Zurich | 106–126 | S | Central Slovakia, 450–520 m: mean 117, range 106–126 (used as a proxy) |
| hornbeam | autumn colour, Zurich | 251–279 | S | same stand: mean 264, range 251–279 |
| all | hardinessC | zone lower edge | N (species page) | birch Z2, alder Z4, plane Z4, poplar Z2, willow Z2 (species, not 'Tristis'), locust Z3, honey locust Z3, tulip Z4, sweetgum Z5, ginkgo Z3, hornbeam Z4 |

L = https://uni-giessen.de/resolveuid/7dc0949f389140cc84053777f40eb960 (PDF, text extracted with pypdf), M = Matsumoto et al. 2003 (https://nagoya.repo.nii.ac.jp/records/5367; PDF text from that record), S = https://jfs.agriculturejournals.cz/pdfs/jfs/2009/01/03.pdf, N = https://plants.ces.ncsu.edu/plants/<slug>/ (read through WebFetch).

## Native rings against described ranges
| asset | source read | described range | ring |
|---|---|---|---|
| birch | en.wikipedia Betula_pendula, EUFORGEN | western Europe to Kazakhstan, Siberia incl. Sakha, Mongolia, Xinjiang, Caucasus, northern Iran, northern Morocco | three rings |
| alder | en.wikipedia Alnus_glutinosa | continental Europe without the far north and south, British Isles, Turkey, Iran, Kazakhstan, North Africa | two rings |
| hornbeam | en.wikipedia Carpinus_betulus, N | western Asia, central, eastern and southern Europe, southern England, to Iran | one ring |
| black locust | en.wikipedia Robinia_pseudoacacia | Appalachians; Ozarks and Ouachitas | two rings |
| honey locust | en.wikipedia Honey_locust | northern Mexico, Gulf coast, Midwest, southern Canada | one ring |
| tulip tree | en.wikipedia Liriodendron_tulipifera | southern Ontario to Illinois, Massachusetts, central Florida, Louisiana | one ring |
| sweetgum | en.wikipedia Liquidambar_styraciflua | Connecticut to Florida, Missouri, Texas; Nuevo León to Nicaragua | two rings |
| ginkgo | en.wikipedia Ginkgo_biloba (first 100 000 characters), N | wild survivors in south-western China; south-central and south-east China | two small rings |

Ring vertices are placed by hand; cultivated and naturalised rings are coarse and not tied to a source.

## Recalled, not read
chillDays, warmthK, warmestMonthC, precipitationMm, limitC, soil, pH, elevation, spacing, planting windows, stage descriptions (sizes and colours) and all trigger values. `source` is therefore `authored-estimate`.

## Open points
- No observation for london-plane-pollarded and honey-locust: no readable page gave dates.
- No autumn observation for alder, poplar, willow, black locust, tulip tree, sweetgum; no dated spring-and-autumn pair at a station for them.
- chillDays is 0 for the eight species planted in mild-winter climates, so that the suitability verdict does not reject Marseille; the calendar triggers are unchanged.
- research.fs.usda.gov (Silvics) answered 403 and srs.fs.usda.gov did not resolve; neither is cited.
- Catalog station ids are `frankfurt` and `zurich-fluntern`, the brief's fixtures use `frankfurt-am-main` and `zurich`.

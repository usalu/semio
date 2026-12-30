# Report botany-6

## What
11 `🌱️habitat/🔣️.json` files (sunflower, maize-row, pampas-grass, common-reed, miscanthus-grass, bamboo-clump, hosta-clump, ivy-on-trellis, potted-monstera, fiddle-leaf-fig, snake-plant), written by `scripts/botany-6/build.py`.

## Proof
- `node 🔨️modules/🌸️phenology/🩺️check/🟦️.ts --asset <the 11>`: 11 pass, 0 fail, 34 observations inside their windows.
- `scripts/botany-6/check.py` (ajv schema, shapely ring validity, rough simulator, approximate normals): use `/usr/bin/python3`; one window missed by one day there (common-reed flowering Zurich, 212 vs 213), passes in the official check.

## Evidence
| asset | observation / limit | value | url read | page says |
|---|---|---|---|---|
| sunflower | seedling @ frankfurt | day 91-151 | https://cms2.lko.at/bio-sonnenblume-helianthus-annuus+2400+3413450 | sow from early April at 7-8 °C soil; emergence month derived |
| sunflower | flowering @ frankfurt | day 152-273 | https://pladias.cz/en/taxon/data/Helianthus%20annuus | flowering months for Czech Republic |
| sunflower | flowering @ zurich-fluntern | day 152-273 | https://pladias.cz/en/taxon/data/Helianthus%20annuus | flowering months for Czech Republic |
| maize-row | seedling @ frankfurt | day 91-151 | https://www.topagrar.com/acker/news/landwirte-sollten-jetzt-die-maisaussaat-planen-20024316.html | sow at soil >= 8 °C; emergence April-May derived |
| maize-row | tasseling @ frankfurt | day 182-304 | https://pladias.cz/en/taxon/data/Zea%20mays | flowering months for Czech Republic |
| maize-row | ripe @ frankfurt | day 244-334 | https://plants.ces.ncsu.edu/plants/zea-mays/ | harvest in fall |
| maize-row | tasseling @ zurich-fluntern | day 182-304 | https://pladias.cz/en/taxon/data/Zea%20mays | flowering months for Czech Republic |
| pampas-grass | spring-regrowth @ frankfurt | day 60-151 | https://hgic.clemson.edu/factsheet/ornamental-grasses/ | cut back late winter/early spring; warm-season grasses start after |
| pampas-grass | flowering @ frankfurt | day 152-334 | https://plants.ces.ncsu.edu/plants/cortaderia-selloana/ | blooms summer, fall, winter |
| pampas-grass | flowering @ zurich-fluntern | day 152-334 | https://plants.ces.ncsu.edu/plants/cortaderia-selloana/ | blooms summer, fall, winter |
| common-reed | shoots @ frankfurt | day 79-120 | https://www.marlin.ac.uk/habitats/detail/304 | shoots emerge late March to late April |
| common-reed | flowering @ frankfurt | day 182-273 | https://pladias.cz/en/taxon/data/Phragmites%20australis | flowering months for Czech Republic |
| common-reed | flowering @ zurich-fluntern | day 213-273 | https://www.infoflora.ch/de/flora/phragmites-australis.html | flowering 8-9 |
| common-reed | flowering @ berlin | day 182-273 | https://pladias.cz/en/taxon/data/Phragmites%20australis | flowering months for Czech Republic |
| miscanthus-grass | new-shoots @ frankfurt | day 60-151 | https://plants.ces.ncsu.edu/plants/miscanthus-sinensis/ | cut back late winter/early spring as new blades appear |
| miscanthus-grass | flowering @ frankfurt | day 182-304 | https://pladias.cz/en/taxon/data/Miscanthus%20sinensis | flowering months for Czech Republic |
| miscanthus-grass | flowering @ zurich-fluntern | day 213-304 | https://www.infoflora.ch/de/flora/miscanthus-sinensis.html | flowering 8-10 |
| bamboo-clump | shooting @ frankfurt | day 121-212 | https://www.mdpi.com/2223-7747/13/24/3592 | Phyllostachys spp. in Hungary shoot May-July (genus, not this species) |
| bamboo-clump | shooting @ zurich-fluntern | day 121-212 | https://www.mdpi.com/2223-7747/13/24/3592 | Phyllostachys spp. in Hungary shoot May-July (genus, not this species) |
| hosta-clump | shoots @ frankfurt | day 60-151 | https://plants.ces.ncsu.edu/plants/hosta/ | leaves emerge in early spring |
| hosta-clump | flowering @ frankfurt | day 152-243 | https://www.rhs.org.uk/plants/8824/hosta-sieboldiana/details | flowers in summer |
| hosta-clump | flowering @ zurich-fluntern | day 152-243 | https://www.rhs.org.uk/plants/8824/hosta-sieboldiana/details | flowers in summer |
| ivy-on-trellis | ripe-berries @ frankfurt | day 32-120 | https://www.waldwissen.net/de/lebensraum-wald/baeume-und-waldpflanzen/straeucher-krautpflanzen/efeu-der-immergruene-kletterer | flowers Sep-Oct, berries ripe Feb-Apr |
| ivy-on-trellis | flowering @ frankfurt | day 244-304 | https://pladias.cz/en/taxon/data/Hedera%20helix | flowering months for Czech Republic |
| ivy-on-trellis | flowering @ zurich-fluntern | day 244-304 | https://www.infoflora.ch/de/flora/hedera-helix.html | flowering 9-10, berries ripen in spring |
| potted-monstera | growth-resumes @ frankfurt | day 60-120 | https://richmond.ces.ncsu.edu/2023/12/winter-considerations-for-house-plants/ | resume fertilising March or April |
| potted-monstera | winter-rest @ frankfurt | day 274-334 | https://www.uvm.edu/extension/news/hibernating-houseplants | no fertiliser from October until March |
| potted-monstera | growth-resumes @ zurich-fluntern | day 60-120 | https://richmond.ces.ncsu.edu/2023/12/winter-considerations-for-house-plants/ | resume fertilising March or April |
| fiddle-leaf-fig | growth-resumes @ frankfurt | day 60-120 | https://richmond.ces.ncsu.edu/2023/12/winter-considerations-for-house-plants/ | resume fertilising March or April |
| fiddle-leaf-fig | winter-rest @ frankfurt | day 274-334 | https://www.uvm.edu/extension/news/hibernating-houseplants | no fertiliser from October until March |
| fiddle-leaf-fig | growth-resumes @ zurich-fluntern | day 60-120 | https://richmond.ces.ncsu.edu/2023/12/winter-considerations-for-house-plants/ | resume fertilising March or April |
| snake-plant | growth-resumes @ frankfurt | day 60-120 | https://richmond.ces.ncsu.edu/2023/12/winter-considerations-for-house-plants/ | resume fertilising March or April |
| snake-plant | winter-rest @ frankfurt | day 274-334 | https://www.uvm.edu/extension/news/hibernating-houseplants | no fertiliser from October until March |
| snake-plant | growth-resumes @ zurich-fluntern | day 60-120 | https://richmond.ces.ncsu.edu/2023/12/winter-considerations-for-house-plants/ | resume fertilising March or April |
| maize-row | hardinessC | -45.6 (zone 2a) | https://plants.ces.ncsu.edu/plants/zea-mays/ | zones 2a-11b |
| pampas-grass | hardinessC | -23.3 | https://plants.ces.ncsu.edu/plants/cortaderia-selloana/ | zones 6a-10b |
| miscanthus-grass | hardinessC | -28.9 | https://plants.ces.ncsu.edu/plants/miscanthus-sinensis/ | zones 5a-9b |
| bamboo-clump | hardinessC | -28.9 | https://plants.ces.ncsu.edu/plants/phyllostachys-aureosulcata/ | zones 5a-10b |
| ivy-on-trellis | hardinessC | -34.4 | https://plants.ces.ncsu.edu/plants/hedera-helix/ | zones 4a-13b |
| potted-monstera | hardinessC | -1.1 | https://plants.ces.ncsu.edu/plants/monstera-deliciosa/ | zones 10a-12b |
| fiddle-leaf-fig | hardinessC | -1.1 | https://plants.ces.ncsu.edu/plants/ficus-lyrata/ | zones 10a-12b |
| snake-plant | hardinessC | -1.1 | https://plants.ces.ncsu.edu/plants/dracaena-trifasciata/ | zones 10a-12b |
| bamboo-clump | limitC | -18 | https://en.wikipedia.org/wiki/Phyllostachys_aureosulcata | culms die back below -18 °C |
| sunflower | thermal sums | base 6.7 °C | https://www.ndsu.edu/agriculture/extension/publications/sunflower-production-guide | GDD table (base 44 °F), used to set stage triggers |

## Recalled (no page read)
Chill days, warmth sums (except the sunflower base), warmest-month and precipitation ranges, limitC (except bamboo), pH, elevation, spacing, planting temperatures and depths, hardiness of sunflower, common-reed and hosta, stage sizes and colours that the asset summary does not give, all thermal/day-length trigger values.

## Regions
| asset | native ring(s) | described range (source) |
|---|---|---|
| sunflower | SW USA + Mexico | AZ, CA, NV, Mexico (NCSU) |
| maize-row | none; origin S Mexico as `cultivated` | origin Mexico (NCSU) |
| pampas-grass | southern South America | "South America" (NCSU); finer outline recalled |
| common-reed | five continental rings | worldwide (Info Flora); outlines recalled |
| miscanthus-grass | E Asia, Indochina, Taiwan/Philippines, Borneo | country list (NCSU); Java, Maluku not drawn |
| bamboo-clump | Zhejiang | Zhejiang (Wikipedia); NCSU says NE China; POWO answered 403 |
| hosta-clump | Japan | Japan (RHS) |
| ivy-on-trellis | Europe to Caucasus/Asia Minor | European-SW Asian (Info Flora); Scandinavia to Russia (NCSU) |
| potted-monstera | S Mexico to Panama | same (NCSU) |
| fiddle-leaf-fig | Sierra Leone to Gabon | CM, GA, GH, GN, CI, LR, NG, SL, TG (NCSU) |
| snake-plant | W and W-central Africa | same (NCSU) |

Naturalised and cultivated rings are coarse and recalled.

## Open
- Observation windows come from month or season statements, so they are wide; no DWD/PEP725/USA-NPN series was read.
- bamboo-clump has only the shooting event (two stations): no page for an autumn event.
- Common-reed native rings and the bamboo native range need a regional flora (POWO, eFloras refused the fetch).
- The tropics cycle calendars by day length or elapsed days; hosta stays dormant without chill, as intended.

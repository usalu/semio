# 🔎️ Report truth: verdicts against where plants really grow

## Result
- Fixture `S/🧫️fixtures/🌱️habitat-places/🔣️.json`: 753 rows, 262 cited pages, every plant ≥4 places where it grows and ≥3 where it cannot. Test `S/🧪️tests/🌱️habitat-places` (feature, Vitest adapter, scipy/numpy/shapely oracle), oracle row `scipy-staffage-habitat-places` in `S/🔮️oracles/🔣️.json`.
- Truth table on the page-read station normals before moving a limit: 125 of 754 rows wrong. Now: 0 of 753.
- Habitat check 67 pass, 0 fail. Both Python oracles and the adapters of habitat-places, phenology, daily-climate and season pass (run with `scripts/engine-climate/run-adapters.mjs`; the repo test runner and `tsc` were not run).
- `Habitat.estimates` added (schema, twin, check `hasPath`, 67 files).
- Engine changes: `T/engine-findings.md`.

## How strong the rows are
- Most "fails" rows apply a zone, heat or drought limit stated on a page to the station's numbers; they are not observed failures. Many "grows" rows rest on a country or native-range statement.
- Pages were read through WebFetch summaries (research sub-agents, one per plant group).
- Changed or dropped weak rows (in `scripts/truth/merge.py`): fails rows whose cited zones did not exclude the station; survival only under mulch or frost cover counts as fails; two plantings marked irrigated.
- Moved limits fit the rows exactly, so the rows test consistency with observed places, not independent prediction.

## Judge by hand
- `common-ash` warmestMonthC up to 31.5 rests on one Tehran park page that does not mention irrigation.
- `multi-stem-birch` hardiness -53.9 rests on the native range reaching Sakha (Yakutsk station).
- `apple-tree` hardiness -40 rests on Fairbanks and Manitoba orchards.
- Japanese cherry is unsuitable at Sydney and Cape Town (chill 60, no southern page that names the species): probably too strict.

## Calendar
Checked with `scripts/truth/years.ts` (8 contrasting stations) and `scripts/truth/years-check.ts` (every station where a plant can grow). Fixed: banana stuck frost-scorched in Rome; cedar, box, laurel, yew, privet, pine, spruce stuck in one state in mild mid-latitudes; honey locust two springs in Rome; ivy flowering in spring and twice a year; maize and sunflower stuck or jumping through stages; pampas, miscanthus, reed not reaching winter in cool summers; house plants resting by day length in the subtropics; observation windows missed after the new normals (10 triggers moved, `retune.py`).

Still open (mostly tropics and tropical highlands, where no temperature or day length changes):
- Stuck all year: banana `wind-torn`; fiddle-leaf fig, monstera, snake plant `autumn-slowdown` near 10-18° latitude; prickly pear `fruit-ripe`; hydrangea `fading`; some deciduous trees at marginal highland stations (`fruit-ripe`).
- Years that do not close (31 December to 1 January jumps a stage): agave, date palm, rosemary, maize in the tropics.
- Fix needs an engine rule for years without seasons (e.g. a tropical calendar branch), not more triggers.

Do not rerun `estimates.py`, `unfit.py`, `retune.py` or `cycle.py`: the habitat files are the source.

## Moved limits

The page behind a moved limit is cited in the habitat file's `references`.

| plant | limits |
| --- | --- |
| agave | precipitationMm[1] 900 → 2120 |
| apple-tree | hardinessC -34.4 → -40; coldestMonthC (new) 14 |
| atlas-cedar | coldestMonthC (new) 14 |
| bamboo-clump | precipitationMm[0] 600 → 520; coldestMonthC (new) 14 |
| black-alder | chillDays 60 → 0; coldestMonthC (new) 15 |
| black-locust | chillDays 30 → 0; warmestMonthC[0] 17 → 15; coldestMonthC (new) 14 |
| boxwood-ball | coldestMonthC (new) 14 |
| cherry-laurel | coldestMonthC (new) 14 |
| common-ash | warmestMonthC[1] 24 → 31.5; coldestMonthC (new) 14 |
| common-lilac | coldestMonthC (new) 14 |
| common-reed | warmestMonthC[1] 35 → 37; precipitationMm[1] 2400 → 2500 |
| crab-apple | warmestMonthC[1] 24 → 24.5; coldestMonthC (new) 14 |
| date-palm | precipitationMm[1] 500 → 1370 |
| dawn-redwood | chillDays 30 → 0; coldestMonthC (new) 14.5 |
| english-oak | chillDays 55 → 0; warmthK 1200 → 800; warmestMonthC[1] 25 → 25.5; coldestMonthC (new) 14 |
| english-yew | precipitationMm[0] 500 → 450; coldestMonthC (new) 14 |
| european-beech | chillDays 70 → 0; warmestMonthC[1] 22 → 25.5; coldestMonthC (new) 14 |
| european-larch | warmestMonthC[1] 21 → 23.5; precipitationMm[0] 500 → 450; coldestMonthC (new) 14 |
| field-maple | warmestMonthC[1] 26 → 26.5; coldestMonthC (new) 14 |
| fig-tree | chillDays 6 → 0; coldestMonthC (new) 15.5 |
| ginkgo | chillDays 45 → 25; coldestMonthC (new) 14 |
| grapevine-row | coldestMonthC (new) 14 |
| hawthorn | coldestMonthC (new) 14 |
| honey-locust | chillDays 30 → 0; warmthK 1800 → 1750; coldestMonthC (new) 14 |
| hornbeam-hedge | coldestMonthC (new) 14 |
| horse-chestnut | warmthK 1200 → 750; warmestMonthC[0] 14 → 12; coldestMonthC (new) 14 |
| hosta-clump | chillDays 40 → 15; warmestMonthC[1] 27 → 27.5; coldestMonthC (new) 14 |
| hydrangea | chillDays 42 → 0; coldestMonthC (new) 15 |
| italian-cypress | warmestMonthC[0] 18 → 17; warmestMonthC[1] 32 → 35.5; precipitationMm[1] 1500 → 1610; coldestMonthC (new) 14 |
| ivy-on-trellis | warmestMonthC[1] 27 → 33.5 |
| japanese-cherry | warmestMonthC[1] 27 → 27.5; coldestMonthC (new) 14 |
| japanese-maple | chillDays 50 → 0; coldestMonthC (new) 14 |
| lavender-bush | coldestMonthC (new) 14 |
| lombardy-poplar | chillDays 40 → 25; coldestMonthC (new) 14 |
| london-plane-pollarded | chillDays 25 → 0; warmestMonthC[1] 28 → 30; coldestMonthC (new) 14 |
| maize-row | warmestMonthC[0] 18 → 14.5; warmestMonthC[1] 32 → 36 |
| miscanthus-grass | coldestMonthC (new) 14 |
| multi-stem-birch | hardinessC -45.6 → -53.9; chillDays 60 → 0; warmestMonthC[1] 24 → 25; precipitationMm[0] 400 → 370; coldestMonthC (new) 14 |
| norway-maple | chillDays 70 → 0; warmthK 1100 → 700; warmestMonthC[0] 13 → 12.5; warmestMonthC[1] 24 → 25.5; precipitationMm[0] 500 → 410; coldestMonthC (new) 14 |
| norway-spruce | chillDays 60 → 51; warmestMonthC[1] 21 → 23.5; coldestMonthC (new) 14 |
| olive-tree | precipitationMm[1] 1200 → 1260; coldestMonthC (new) 14 |
| pampas-grass | warmestMonthC[1] 30 → 33.5; coldestMonthC (new) 14 |
| potted-monstera | warmthK 5000 → 2900; warmestMonthC[0] 20 → 19; precipitationMm[0] 1000 → 790 |
| prickly-pear | precipitationMm[1] 1000 → 1260 |
| privet-hedge | coldestMonthC (new) 15.5 |
| red-oak | coldestMonthC (new) 14 |
| rhododendron | warmestMonthC[1] 24 → 25; coldestMonthC (new) 14 |
| rowan | coldestMonthC (new) 14 |
| saguaro-cactus | warmestMonthC[0] 27 → 23 |
| saucer-magnolia | chillDays 30 → 0; coldestMonthC (new) 14 |
| scots-pine | warmestMonthC[1] 22 → 24.5; coldestMonthC (new) 14 |
| shrub-rose | chillDays 20 → 0; warmestMonthC[1] 30 → 35.5 |
| small-leaved-lime | chillDays 70 → 64; warmestMonthC[1] 25 → 27.5; coldestMonthC (new) 14 |
| snake-plant | precipitationMm[1] 2000 → 3090 |
| stone-pine | warmestMonthC[0] 19 → 17; warmestMonthC[1] 29 → 33.5; coldestMonthC (new) 14.5 |
| sunflower | warmestMonthC[1] 32 → 36 |
| sweetgum | chillDays 30 → 0; warmestMonthC[0] 19 → 14.5; precipitationMm[0] 600 → 490; coldestMonthC (new) 19 |
| sycamore-maple | warmthK 1000 → 700; warmestMonthC[1] 22 → 25.5; coldestMonthC (new) 14 |
| tree-fern | precipitationMm[0] 600 → 510 |
| tulip-tree | chillDays 40 → 0; warmestMonthC[0] 17 → 14.5; coldestMonthC (new) 14 |
| weeping-willow | chillDays 25 → 0; coldestMonthC (new) 14 |
| windmill-palm | warmthK 2200 → 1700; warmestMonthC[1] 29 → 29.5; warmestMonthC[0] 16 → 15; coldestMonthC (new) 14 |
| wisteria-pergola | chillDays 30 → 0; coldestMonthC (new) 14.5 |

## Verdicts

`nati` native, `thri` thrives, `marg` marginal, `shel` sheltered-only, `unsu` unsuitable; `*` irrigated. Page and wording per cell: the fixture.

| plant | grows | edge | fails |
| --- | --- | --- | --- |
| agave | addis-ababa thri, brisbane thri, cape-town thri, chihuahua nati, singapore thri, valletta thri |  | chicago shel, moscow shel, oslo-blindern shel, yakutsk shel |
| apple-tree | hobart thri, neuquen* thri, shimla thri, winnipeg thri | fairbanks marg | kuala-lumpur unsu, manaus unsu, singapore unsu, verkhoyansk unsu |
| atlas-cedar | auckland thri, edinburgh thri, geneva-cointrin thri, ifrane nati, london thri, lugano thri, marseille thri, paris-montsouris thri |  | harbin unsu, lagos unsu, singapore unsu, winnipeg unsu, yakutsk unsu |
| bamboo-clump | beijing thri, hangzhou nati, london thri, new-york thri | chicago thri | fairbanks shel, manila unsu, singapore unsu, winnipeg shel, yakutsk shel |
| banana-plant | chongqing nati, paris-montsouris thri, tokyo thri | london marg | chicago shel, harbin shel, ulaanbaatar shel, winnipeg shel, yakutsk shel |
| black-alder | auckland thri, dublin nati, london nati, lugano nati, ponta-delgada thri, zurich nati |  | dubai unsu, manaus unsu, miami unsu, singapore unsu, verkhoyansk unsu |
| black-locust | adelaide thri, edinburgh thri, melbourne thri, perth thri, santiago* thri, vancouver thri |  | manaus unsu, miami unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| boxwood-ball | atlanta thri, brussels-uccle thri, ifrane nati, istanbul thri, london nati | helsinki-kaisaniemi thri | bangkok unsu, singapore unsu, winnipeg shel, yakutsk shel |
| cherry-laurel | auckland thri, christchurch thri, edinburgh thri, istanbul nati, london thri, seattle thri |  | bangkok unsu, harbin shel, singapore unsu, winnipeg shel, yakutsk shel |
| common-ash | christchurch thri, dublin nati, london nati, melbourne thri, paris-montsouris nati, sofia nati, stockholm nati, tehran* thri, vancouver thri |  | bangkok unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| common-lilac | boston thri, chicago thri, harbin thri | fairbanks marg | bangkok unsu, havana unsu, miami unsu, singapore unsu |
| common-reed | baghdad* nati, bergen-florida nati, dubai* thri, minsk nati, new-york nati, riga nati |  | summit-greenland unsu, utqiagvik shel, verkhoyansk shel, yakutsk shel |
| crab-apple | chicago thri, copenhagen nati, dublin nati, london nati, oslo-blindern nati, stockholm nati | helsinki-kaisaniemi nati | manaus unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| date-palm | baghdad* thri, dubai* thri, marrakesh* thri, phoenix* thri, riyadh* thri | miami marg | beijing unsu, chicago unsu, kuching unsu, kyiv unsu, moscow unsu |
| dawn-redwood | amsterdam thri, boston thri, copenhagen thri, london thri, los-angeles* thri, new-york thri, st-louis thri, sydney thri, tokyo thri, yichang thri |  | manila unsu, singapore unsu, winnipeg unsu, yakutsk unsu |
| english-oak | cape-town thri, melbourne thri, new-york thri, paris-montsouris nati, vancouver thri | sydney thri, tromso marg | bangkok unsu, miami unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| english-yew | edinburgh nati, ifrane thri, london nati, prague nati, valentia thri, warsaw nati | helsinki-kaisaniemi thri, ponta-delgada marg | bangkok unsu, harbin unsu, singapore unsu, winnipeg unsu, yakutsk unsu |
| european-beech | boston thri, christchurch thri, edinburgh thri, paris-montsouris nati, vancouver thri, vienna nati | atlanta marg, cape-town marg, montreal thri | dubai unsu, manila unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| european-larch | berlin thri, boston thri, christchurch thri, davos nati, innsbruck nati, oslo-blindern thri, prague thri, seattle thri | london thri | atlanta unsu, bangkok unsu, dubai unsu, miami unsu, singapore unsu |
| fiddle-leaf-fig | abidjan nati, douala nati, honolulu* thri, lagos nati, singapore thri |  | chicago unsu, london unsu, new-orleans shel, paris-montsouris unsu, tucson unsu |
| field-maple | ifrane nati, london nati, melbourne thri, new-york thri, paris-montsouris nati, tbilisi nati, vancouver thri |  | bangkok unsu, manila unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| fig-tree | athens nati, jerusalem nati, lisbon nati, porto-alegre thri, san-francisco thri | budapest thri, london thri | moscow unsu, singapore unsu, toronto unsu, winnipeg unsu, yakutsk unsu |
| ginkgo | auckland thri, buenos-aires thri, london thri, seoul thri, shanghai thri, tokyo thri |  | manaus unsu, miami unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| grapevine-row | christchurch thri, neuquen* thri, santiago* thri, sion* thri |  | fairbanks shel, miami unsu, verkhoyansk shel, winnipeg shel, yakutsk shel |
| hawthorn | christchurch thri, dublin nati, ifrane nati, london nati, seattle thri |  | manaus unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| honey-locust | buenos-aires thri, halifax thri, london thri, montevideo thri, salt-lake-city* thri, sydney thri, toronto thri |  | manaus unsu, miami unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| hornbeam-hedge | brussels-uccle nati, istanbul nati, london thri, paris-montsouris nati, warsaw nati | helsinki-kaisaniemi thri | manaus unsu, miami unsu, singapore unsu, verkhoyansk unsu, yakutsk shel |
| horse-chestnut | christchurch thri, new-york thri, paris-montsouris thri, reykjavik thri, sofia thri, vancouver thri | tromso marg | bangkok unsu, dubai unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| hosta-clump | atlanta* thri, minneapolis thri, tokyo nati, toronto thri | new-orleans marg | manila unsu, miami unsu, phoenix unsu, singapore unsu |
| hydrangea | auckland thri, brest thri, ponta-delgada thri, tokyo thri |  | aswan unsu, fairbanks shel, riyadh unsu, singapore unsu, winnipeg shel, yakutsk unsu |
| italian-cypress | cape-town thri, heraklion nati, london thri, new-orleans thri, nicosia nati, phoenix* thri, rome thri | edinburgh marg | harbin shel, manaus unsu, minneapolis shel, moscow shel, singapore unsu, winnipeg shel |
| ivy-on-trellis | lisbon nati, london nati, melbourne thri, seattle thri, vancouver thri | phoenix* marg, stockholm thri | aswan unsu, dikson shel, verkhoyansk unsu, yakutsk shel |
| japanese-cherry | new-york thri, paris-montsouris thri, seattle thri, tokyo thri, vancouver thri |  | bangkok unsu, fairbanks unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| japanese-maple | christchurch thri, london thri, new-york thri, paris-montsouris thri, seoul thri, sydney thri, tokyo nati, vancouver thri |  | bangkok unsu, dubai unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| lavender-bush | hobart thri, madrid-retiro thri, marseille nati, rome nati, sapporo thri |  | kuala-lumpur unsu, manila unsu, singapore unsu, verkhoyansk shel, yakutsk shel |
| lombardy-poplar | buenos-aires thri, leh* thri, milan thri, neuquen* thri, rome thri |  | kuala-lumpur unsu, manaus unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| london-plane-pollarded | budapest thri, buenos-aires thri, johannesburg thri, london thri, melbourne thri, santiago* thri, shanghai thri, sydney thri | edinburgh marg | manaus unsu, miami unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| maize-row | baghdad* thri, cairo* thri, cusco thri, phoenix* thri, winnipeg thri | helsinki-kaisaniemi thri | dikson unsu, iqaluit unsu, longyearbyen unsu, reykjavik unsu, swakopmund unsu |
| miscanthus-grass | auckland thri, chicago thri, christchurch thri, seoul nati, sydney thri, tokyo nati, toronto thri |  | bangkok unsu, ulaanbaatar shel, winnipeg shel, yakutsk shel |
| multi-stem-birch | astana nati, christchurch thri, ulaanbaatar thri, urumqi thri, yakutsk nati | los-angeles* marg, sydney thri | manaus unsu, miami unsu, singapore unsu, verkhoyansk unsu |
| norway-maple | anchorage thri, new-york thri, paris-montsouris thri, sofia nati, toronto thri, tromso thri, vancouver thri | los-angeles marg, sydney thri | bangkok unsu, miami unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| norway-spruce | boston thri, helsinki-kaisaniemi nati, moscow nati, oslo-blindern nati, stockholm thri, zurich thri | san-francisco marg, tromso thri | atlanta unsu, bangkok unsu, cairo unsu, phoenix unsu, singapore unsu |
| olive-tree | adelaide thri, athens nati, perth* thri, salta* thri, seville nati, sydney thri, tunis nati | lugano marg | manaus unsu, minneapolis unsu, moscow unsu, singapore unsu, yakutsk unsu |
| pampas-grass | buenos-aires nati, lisbon thri, marseille thri, montevideo nati, san-francisco thri | phoenix* marg | fairbanks shel, harbin shel, singapore unsu, winnipeg shel, yakutsk shel |
| potted-monstera | auckland thri, guatemala-city nati, lisbon thri, palermo* thri, singapore thri, tuxtepec nati | brest marg | chicago shel, london unsu, moscow shel, zurich shel |
| prickly-pear | adelaide thri, mexico-city thri, palermo thri, tunis thri, valletta thri, windhoek thri | lugano marg | minneapolis shel, moscow shel, winnipeg shel, yakutsk shel |
| privet-hedge | buenos-aires thri, christchurch thri, dublin nati, london nati, mexico-city thri, warsaw nati |  | bangkok unsu, manaus unsu, singapore unsu, verkhoyansk shel, yakutsk shel |
| red-oak | atlanta nati, kyiv thri, melbourne thri, minneapolis nati, new-york nati, paris-montsouris thri, sofia thri, vancouver thri |  | bangkok unsu, miami unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| rhododendron | brussels-uccle thri, edinburgh thri, istanbul thri, london thri, valentia thri |  | aswan unsu, riyadh unsu, singapore unsu, yakutsk shel |
| rosemary-bush | a-coruna thri, algiers nati, athens nati, auckland thri, istanbul thri, lisbon thri |  | chicago shel, minneapolis shel, moscow shel, yakutsk shel |
| rowan | anchorage thri, davos nati, reykjavik nati, tromso thri | basel-binningen nati, fairbanks marg | bangkok unsu, dubai unsu, miami unsu, singapore unsu |
| saguaro-cactus | las-vegas* thri, phoenix nati, tucson nati | los-angeles marg | chicago unsu, denver unsu, jackson-hole unsu, salt-lake-city unsu |
| saucer-magnolia | boston thri, chicago thri, kyiv thri, san-francisco* thri, sydney thri |  | bangkok unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| scots-pine | ankara thri, arkhangelsk nati, braemar nati, christchurch thri, stockholm nati, toronto thri, ulaanbaatar thri, warsaw nati |  | atlanta unsu, bangkok unsu, dubai unsu, miami unsu, singapore unsu |
| shrub-rose | adelaide* thri, christchurch thri, phoenix* thri, tucson* thri | honolulu* thri | fairbanks shel, utqiagvik unsu, verkhoyansk unsu |
| small-leaved-lime | atlanta thri, berlin nati, chicago thri, melbourne thri, new-york thri, paris-montsouris nati, sofia nati, vancouver thri |  | bangkok unsu, dubai unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| snake-plant | apia thri, brisbane thri, honiara thri, lagos nati, noumea thri, papeete thri |  | chicago shel, london shel, paris-montsouris shel, winnipeg shel, zurich shel |
| stone-pine | beirut thri, cape-town thri, istanbul thri, lisbon thri, london thri, rome thri, san-francisco thri, sydney thri | edinburgh marg, phoenix* marg | harbin unsu, helsinki-kaisaniemi unsu, minneapolis unsu, moscow unsu, singapore unsu |
| sunflower | baghdad* thri, buenos-aires thri, cairo* thri, seville thri, winnipeg thri |  | iqaluit unsu, kuching unsu, longyearbyen unsu, manaus unsu, reykjavik unsu, singapore unsu |
| sweetgum | bogota thri, buenos-aires thri, cape-town thri, guatemala-city thri, johannesburg thri, london thri, milan thri, santiago* thri, sydney thri |  | manaus unsu, singapore unsu, verkhoyansk unsu, winnipeg unsu, yakutsk unsu |
| sycamore-maple | christchurch thri, hobart thri, new-york thri, paris-montsouris thri, reykjavik thri, tromso thri, vancouver thri |  | manila unsu, phoenix unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| tree-fern | hobart nati, melbourne nati, plymouth thri, ponta-delgada thri, valentia thri | london thri | alice-springs unsu, aswan unsu, moscow shel, riyadh unsu, yakutsk shel |
| tulip-tree | bogota thri, brussels-uccle thri, buenos-aires thri, london thri, milan thri, santiago* thri, sydney thri, tokyo thri | helsinki-kaisaniemi marg | dubai unsu, manaus unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| weeping-willow | adelaide thri, christchurch thri, london thri, melbourne thri, montreal thri, sydney thri |  | dubai unsu, manaus unsu, singapore unsu, verkhoyansk unsu, yakutsk unsu |
| windmill-palm | auckland thri, brussels-uccle thri, dublin thri, kagoshima nati, lugano thri, vancouver thri, yichang nati |  | harbin shel, singapore unsu, ulaanbaatar shel, verkhoyansk unsu, yakutsk shel |
| wisteria-pergola | atlanta thri, beijing nati, los-angeles* thri, tokyo thri |  | bangkok unsu, singapore unsu, verkhoyansk unsu, winnipeg unsu, yakutsk unsu |
| yucca | guatemala-city nati, lisbon thri, merida nati, san-francisco thri, san-jose-cr nati, san-juan thri |  | berlin shel, chicago shel, moscow shel, zurich shel |

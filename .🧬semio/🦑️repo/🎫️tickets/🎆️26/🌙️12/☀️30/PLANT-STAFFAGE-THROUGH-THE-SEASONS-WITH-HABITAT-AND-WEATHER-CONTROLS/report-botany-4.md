# 🌱️ botany-4: habitat files of conifers and evergreen shrubs

## What
`S/🗂️catalog/🌳️vegetation/<asset>/🌱️habitat/🔣️.json` for european-larch, norway-spruce, scots-pine, stone-pine, atlas-cedar, italian-cypress, english-yew, dawn-redwood, boxwood-ball, privet-hedge, cherry-laurel. 5 to 7 stages each. Extra script: `scripts/botany-4/elsewhere.mjs` (year and verdict at Rome, Singapore, Cairo, Moscow).

## Proof
Habitat check on the 11 assets: 11 pass, 0 fail (schema, semantic rules, every observation).

## Evidence
Pages were read through WebFetch, which answers from the page text through a small model. Windows are whole months as the page states them. They are not station measurements, except the Thünen row.

| asset | observation or limit | value | url read | page says |
| --- | --- | --- | --- | --- |
| european-larch | flowering | days 60-151 | https://www.baumkunde.de/Larix_decidua/ | March to May |
| european-larch | autumn-gold | 274-334 | https://www.waldwissen.net/de/lebensraum-wald/baeume-und-waldpflanzen/nadelbaeume/die-laerche | golden in October and November |
| european-larch | hardiness -40; range | | https://de.wikipedia.org/wiki/Europäische_Lärche | survives -40 °C; Alps, Sudetes, Carpathians, lowland Poland; to 2500 m |
| norway-spruce | new-shoots 121-151; flowering 121-181 | | https://de.wikipedia.org/wiki/Gemeine_Fichte | "Maitrieb"; flowers May to June; range Europe without British Isles and Iberia, into Asia |
| scots-pine | candles | 116-146 (131 ± 15) | https://blumwald.thuenen.de/en/level-ii/auswertungen/phenology | DWD national mean start of young shoots: day 131 |
| scots-pine | flowering; range | 91-151 | https://de.wikipedia.org/wiki/Waldkiefer | April to May; Europe to Siberia, Lapland to Spain and Turkey |
| stone-pine | cones-ripe | 244-334 | https://www.baumkunde.de/Pinus_pinea/ | ripe in autumn to late autumn |
| stone-pine | hardiness -12.2 | Z8 | https://conifers.org/pi/Pinus_pinea.php | zone 8; native range unclear, probably Iberia only |
| stone-pine | range | | https://en.wikipedia.org/wiki/Stone_pine | native Iberia, elsewhere introduced long ago |
| atlas-cedar | flowering | 244-334 | https://en.wikipedia.org/wiki/Cedrus | cedars shed pollen in autumn |
| atlas-cedar | hardiness -23.3; range | Z6 | https://plants.ces.ncsu.edu/plants/cedrus-atlantica/ , https://en.wikipedia.org/wiki/Cedrus_atlantica | zones 6a-9b; Rif, Atlas, Algerian Tell |
| italian-cypress | flowering | 32-105 | https://en.wikipedia.org/wiki/Cupressus_sempervirens | pollen in late winter; native eastern Mediterranean to Iran, wild stands in North Africa |
| italian-cypress | hardiness -17.8 | Z7 | https://plants.ces.ncsu.edu/plants/cupressus-sempervirens/ | zones 7a-10b |
| english-yew | flowering 32-90 (Zurich to 120); arils-ripe 213-304 | | https://de.wikipedia.org/wiki/Europäische_Eibe | February to March, colder places April to May; seeds ripe August to October; Azores and Atlas to Iran |
| english-yew | hardiness -23.3 | Z6 | https://plants.ces.ncsu.edu/plants/taxus-baccata/ | zones 6a-7b |
| dawn-redwood | full-leaf 91-151; autumn-colour 274-334 | | https://de.wikipedia.org/wiki/Urweltmammutbaum | needles fully developed in May; colours October to November; relicts in Chongqing, Hubei, Hunan |
| dawn-redwood | hardiness -28.9 | Z5 | https://www.conifers.org/cu/Metasequoia.php | zone 5 |
| boxwood-ball | flowering | 60-151 | https://de.wikipedia.org/wiki/Buchsbaum | March to May; France, southern England, North Africa to north Iran |
| boxwood-ball | hardiness -28.9 | Z5 | https://plants.ces.ncsu.edu/plants/buxus-sempervirens/ | zones 5a-8b; orange-green in winter |
| privet-hedge | flowering; range | 121-212 | https://de.wikipedia.org/wiki/Gewöhnlicher_Liguster | May into July; semi-evergreen; Morocco, Europe, Caucasus, north-west Iran |
| privet-hedge | fruit-ripe; hardiness -34.4 | 244-334, Z4 | https://plants.ces.ncsu.edu/plants/ligustrum-vulgare/ | fruit black in fall; zones 4a-7b |
| cherry-laurel | flowering; range | 91-151 | https://de.wikipedia.org/wiki/Lorbeerkirsche | April to May; south-east Europe, Asia Minor, Caucasus, Iran |
| cherry-laurel | fruit-ripe; hardiness -23.3 | 152-243, Z6 | https://plants.ces.ncsu.edu/plants/prunus-laurocerasus/ | fruit in summer; zones 6a-8b |

## Recalled (no page read, no reference attached)
- chillDays, warmthK, warmestMonthC, precipitationMm, limitC, pH, spacing, planting temperatures and depths, stage descriptions (sizes, colours), trigger thresholds.
- hardiness of norway-spruce and scots-pine (-45.6). baumkunde.de gives -28 and -36 °C; not used, since they would reject their boreal native range.
- Region ring coordinates are hand-drawn from the described ranges, not traced from chorology maps (EUFORGEN maps were not read as images).
- chillDays is 0 for stone-pine, atlas-cedar, italian-cypress, english-yew, boxwood, privet, cherry-laurel: with smooth normals Rome has no chill day, and any positive value marked them unsuitable there.

## Disagreements
- Stone pine zone: NC State 7a, Gymnosperm Database 8 (used). Cones: baumkunde autumn (used), Gymnosperm Database April.
- Atlas cedar pollen: Wikipedia (Cedrus) autumn (used); the Gymnosperm Database wording suggests spring for Mediterranean cedars.

## Open points
- No phenological network data beyond the one Thünen/DWD row. No observation of a second season event for stone-pine and italian-cypress, and none at a clearly warmer or colder station for spruce, pine, yew and laurel: no readable page gave one.
- Larch needle flush, larch needle fall and spruce cone ripeness have no observation.
- In Singapore every plant stays in one stage all year (the summer stage; larch included); in Cairo several unsuitable plants stay in their ripe-fruit stage.
- The station ids in `🗂️catalog/🌍️climate` changed while this work ran. These files use `frankfurt-am-main`, `zurich`, `berlin`, `rome`; the check passed with the catalog as of 2026-12-30 01:30. Other habitat files still named `frankfurt`, `zurich-fluntern`, `london-heathrow`, `rome-ciampino` when last looked.

# 📚️ Source check of the plant data

## Result
- All 67 `climate.hardinessC`: 63 follow from a cited zone and the citation states the zones; 4 are listed in `estimates` (apple-tree, tree-fern, multi-stem-birch, scots-pine).
- Habitat check 67 pass, 0 fail. habitat-places and phenology adapters pass; both Python oracles exit 0 (757 places agree). Season and daily-climate adapters pass; `house-phenology` does not load under `run-adapters.mjs` (JSON import attribute) and was not run.

## Hardiness changes

| plant | old | new | source |
| --- | --- | --- | --- |
| lombardy-poplar | -45.6 | -34.4 | naturadb.de/pflanzen/populus-nigra-italica (zone 4) |
| hosta-clump | -40 | -34.4 | PFAF Hosta sieboldiana (zones 4-8) |
| prickly-pear | -6.7 | -12.2 | PFAF Opuntia ficus-indica (zones 8-11) |
| apple-tree | -40 sourced | -40 estimate | NC State gives 4a (-34.4) |
| tree-fern | -6.7 sourced | -6.7 estimate | RHS -5 °C; PFAF zones 7-10 |
| multi-stem-birch | -53.9 sourced | -53.9 estimate | NC State 2a-7b; -45.6 fails the observed Yakutsk row |
| scots-pine | -53.9 sourced | -53.9 estimate | conifers.org zones 1-4; -51.1 fails the Yakutsk row |

## All hardiness values

| plant | value | source read |
| --- | --- | --- |
| agave | -12.2 | https://plants.ces.ncsu.edu/plants/agave-americana/ |
| apple-tree | -40 | estimate |
| atlas-cedar | -23.3 | https://plants.ces.ncsu.edu/plants/cedrus-atlantica/ |
| bamboo-clump | -28.9 | https://plants.ces.ncsu.edu/plants/phyllostachys-aureosulcata/ |
| banana-plant | -17.8 | https://pfaf.org/user/Plant.aspx?LatinName=Musa+basjoo |
| black-alder | -34.4 | https://plants.ces.ncsu.edu/plants/alnus-glutinosa/ |
| black-locust | -40.0 | https://plants.ces.ncsu.edu/plants/robinia-pseudoacacia/ |
| boxwood-ball | -28.9 | https://plants.ces.ncsu.edu/plants/buxus-sempervirens/ |
| cherry-laurel | -23.3 | https://plants.ces.ncsu.edu/plants/prunus-laurocerasus/ |
| common-ash | -28.9 | https://pfaf.org/user/Plant.aspx?LatinName=Fraxinus+excelsior |
| common-lilac | -40 | https://plants.ces.ncsu.edu/plants/syringa-vulgaris/ |
| common-reed | -34.4 | https://pfaf.org/user/Plant.aspx?LatinName=Phragmites+australis |
| crab-apple | -34.4 | https://plants.ces.ncsu.edu/plants/malus-sylvestris/ |
| date-palm | -12.2 | https://pfaf.org/user/Plant.aspx?LatinName=Phoenix+dactylifera |
| dawn-redwood | -28.9 | https://www.conifers.org/cu/Metasequoia.php |
| english-oak | -28.9 | https://plants.ces.ncsu.edu/plants/quercus-robur/ |
| english-yew | -23.3 | https://plants.ces.ncsu.edu/plants/taxus-baccata/ |
| european-beech | -34.4 | https://plants.ces.ncsu.edu/plants/fagus-sylvatica/ |
| european-larch | -40 | https://www.treesandshrubsonline.org/articles/larix/larix-decidua/ |
| fiddle-leaf-fig | -1.1 | https://plants.ces.ncsu.edu/plants/ficus-lyrata/ |
| field-maple | -28.9 | https://plants.ces.ncsu.edu/plants/acer-campestre/ |
| fig-tree | -17.8 | https://plants.ces.ncsu.edu/plants/ficus-carica/ |
| ginkgo | -40.0 | https://plants.ces.ncsu.edu/plants/ginkgo-biloba/ |
| grapevine-row | -23.3 | https://plants.ces.ncsu.edu/plants/vitis-vinifera/ |
| hawthorn | -34.4 | https://plantdatabase.uconn.edu/detail.php?pid=149 |
| honey-locust | -34.4 | https://plants.ces.ncsu.edu/plants/gleditsia-triacanthos-f-inermis/ |
| hornbeam-hedge | -34.4 | https://plants.ces.ncsu.edu/plants/carpinus-betulus/ |
| horse-chestnut | -34.4 | https://plants.ces.ncsu.edu/plants/aesculus-hippocastanum/ |
| hosta-clump | -34.4 | https://pfaf.org/user/Plant.aspx?LatinName=Hosta+sieboldiana |
| hydrangea | -23.3 | https://plants.ces.ncsu.edu/plants/hydrangea-macrophylla/ |
| italian-cypress | -17.8 | https://plants.ces.ncsu.edu/plants/cupressus-sempervirens/ |
| ivy-on-trellis | -34.4 | https://plants.ces.ncsu.edu/plants/hedera-helix/ |
| japanese-cherry | -28.9 | https://plants.ces.ncsu.edu/plants/prunus-serrulata/ |
| japanese-maple | -28.9 | https://plants.ces.ncsu.edu/plants/acer-palmatum/ |
| lavender-bush | -28.9 | https://plants.ces.ncsu.edu/plants/lavandula-angustifolia/ |
| lombardy-poplar | -34.4 | https://www.naturadb.de/pflanzen/populus-nigra-italica/ |
| london-plane-pollarded | -34.4 | https://plants.ces.ncsu.edu/plants/platanus-x-acerifolia/ |
| maize-row | -45.6 | https://plants.ces.ncsu.edu/plants/zea-mays/ |
| miscanthus-grass | -28.9 | https://plants.ces.ncsu.edu/plants/miscanthus-sinensis/ |
| multi-stem-birch | -53.9 | estimate |
| norway-maple | -40.0 | https://plants.ces.ncsu.edu/plants/acer-platanoides/ |
| norway-spruce | -45.6 | https://plants.ces.ncsu.edu/plants/picea-abies/ |
| olive-tree | -12.2 | https://plants.ces.ncsu.edu/plants/olea-europaea/ |
| pampas-grass | -23.3 | https://plants.ces.ncsu.edu/plants/cortaderia-selloana/ |
| potted-monstera | -1.1 | https://plants.ces.ncsu.edu/plants/monstera-deliciosa/ |
| prickly-pear | -12.2 | https://pfaf.org/user/Plant.aspx?LatinName=Opuntia+ficus-indica |
| privet-hedge | -34.4 | https://plants.ces.ncsu.edu/plants/ligustrum-vulgare/ |
| red-oak | -34.4 | https://plants.ces.ncsu.edu/plants/quercus-rubra/ |
| rhododendron | -23.3 | https://plants.ces.ncsu.edu/plants/rhododendron-ponticum/ |
| rosemary-bush | -12.2 | https://plants.ces.ncsu.edu/plants/salvia-rosmarinus/ |
| rowan | -40 | https://plants.ces.ncsu.edu/plants/sorbus-aucuparia/ |
| saguaro-cactus | -6.7 | https://pfaf.org/user/Plant.aspx?LatinName=Carnegiea+gigantea |
| saucer-magnolia | -34.4 | https://plants.ces.ncsu.edu/plants/magnolia-x-soulangeana/ |
| scots-pine | -53.9 | estimate |
| shrub-rose | -28.9 | https://www.chicagobotanic.org/plantcollections/plantfinder/rosa_meipeporia--landscape_rose |
| small-leaved-lime | -37.2 | https://plants.ces.ncsu.edu/plants/tilia-cordata/ |
| snake-plant | -1.1 | https://plants.ces.ncsu.edu/plants/dracaena-trifasciata/ |
| stone-pine | -12.2 | https://www.conifers.org/pi/Pinus_pinea.php |
| sunflower | -45.6 | https://pfaf.org/user/Plant.aspx?LatinName=Helianthus+annuus |
| sweetgum | -28.9 | https://plants.ces.ncsu.edu/plants/liquidambar-styraciflua/ |
| sycamore-maple | -34.4 | https://plants.ces.ncsu.edu/plants/acer-pseudoplatanus/ |
| tree-fern | -6.7 | estimate |
| tulip-tree | -34.4 | https://plants.ces.ncsu.edu/plants/liriodendron-tulipifera/ |
| weeping-willow | -45.6 | https://plants.ces.ncsu.edu/plants/salix-alba/ |
| windmill-palm | -12.2 | https://pfaf.org/user/Plant.aspx?LatinName=Trachycarpus+fortunei |
| wisteria-pergola | -28.9 | https://plants.ces.ncsu.edu/plants/wisteria-sinensis/ |
| yucca | -1.1 | https://plants.ces.ncsu.edu/plants/yucca-elephantipes/ |

## Observations

| plant | old | new | source or reason |
| --- | --- | --- | --- |
| agave | rome winter-rest 305-59 | 335-59 | RHS: winter |
| agave | rome spring-growth 60-181 | removed | PFAF page says nothing on the season of growth |
| italian-cypress | rome flowering 32-105 | 335-59 | en.wikipedia: late winter |
| honey-locust | frankfurt-am-main leaf-out 121-166 | 60-151 | UConn: late spring |
| hosta-clump | frankfurt-am-main autumn-yellow 244-304 | 244-334 | t-online: autumn |
| miscanthus-grass | frankfurt-am-main autumn-colour 244-304 | 244-334 | t-online: autumn, September for red sorts |
| olive-tree | seville fruit-ripe 264-31 | 264-334 | PFAF: late September to November |
| olive-tree | rome fruit-ripe 264-31 | 264-334 | PFAF: late September to November |
| tulip-tree | frankfurt-am-main flowering 121-165 | 91-181 (new source) | Silvics: April to June |
| tulip-tree | marseille flowering 121-165 | 91-181 (new source) | Silvics: April to June |
| tulip-tree | atlanta autumn-colour 244-304 | 244-334 | NC State: fall |
| windmill-palm | yichang flowering 60-172 | 60-151 | spring |
| windmill-palm | zurich flowering 60-172 | 60-151 | spring |
| weeping-willow | frankfurt-am-main flowering 91-151 | 60-151 | NC State: spring |
| sweetgum | frankfurt-am-main leaf-out 91-151 | 60-151 (new source) | TSO: first flush in spring; NC State page has no leaf-out |
| sweetgum | marseille leaf-out 91-151 | 60-151 (new source) | TSO: first flush in spring; NC State page has no leaf-out |
| sweetgum | frankfurt-am-main autumn-colour 244-304 | 244-334 | NaturaDB: autumn |
| london-plane-pollarded | frankfurt-am-main leaf-out 60-151 | removed | NC State page has no leafing-out time |
| london-plane-pollarded | new-york autumn-colour 274-304 | 244-334 | UConn: fall |
| apple-tree | frankfurt-am-main fruit-ripe 213-304 | 213-334 | NC State: late summer and fall |
| red-oak | frankfurt-am-main flowering 115-151 | 121-151 | Uni Münster: May |
| red-oak | atlanta flowering 75-151 | 91-151 | Silvics: April or May |
| lombardy-poplar | frankfurt-am-main flowering 74-120 | 80-120 | LWF: Ende März bis April |
| tree-fern | sydney crosiers 244-334 | 244-59 (new source) | ANBG: spring and summer |
| tree-fern | london crosiers 60-151 | 60-243 | RHS: mid-spring to mid-summer |
| tree-fern | london unfurling 60-212 | 60-243 | RHS: mid-spring to mid-summer |
| european-larch | frankfurt-am-main needle-flush 80-115 | 86-115 | DWD calendar names the season Erstfrühling |
| european-larch | frankfurt-am-main needle-fall 309-345 | 309-44 | DWD calendar names the season Winter |
| european-larch | berlin needle-fall 309-345 | 309-44 | DWD calendar names the season Winter |
| english-oak | frankfurt-am-main flowering 105-129 | removed | the Hesse annex has no oak flowering |
| ginkgo | tokyo flowering 90-142 | removed | Nagoya record page gives no date |
| ginkgo | tokyo leaf-fall 304-351 | 304-351 (new source) | JMA Tokyo 338 and 341; Nagoya page gives no date |
| small-leaved-lime | frankfurt-am-main autumn-colour 280-304 | 288-304 | NW-FVA poster: spät im Oktober |

Season-only sources keep or got the whole season; the citation says so.

## Triggers tuned (no observation moved to fit)

agave winter-rest after 60 → 92 days; red-oak flowering 225 → 240 K; small-leaved-lime autumn-colour cold 30 → 40 K and latest day length 11 → 10.6 h; windmill-palm flowering 150 → 70 K.

## PDFs read (text extracted with PDFKit)
- Hesse annex: every observation citing it matches the table, except oak flowering, which the annex does not contain (removed).
- Also checked and supporting their observations: RP Darmstadt vine, NW-FVA lime, FCPG017, Woodland Trust autumn 2025, DWD calendar, clock and journal, LWF field maple, poplar and spruce, Schieber, Memišević, Arba, Silvics red oak.

## Still weak
- HTML pages were read as text downloaded with curl and searched by keyword, not read in full.
- hornbeam-hedge Zurich observations come from a Slovak station (Schieber).
- japanese-cherry Tokyo flowering cites a US National Park Service page (two weeks after Yoshino), not a Tokyo date.
- honey-locust Chicago autumn-colour rests on one Morton Arboretum note of 6 October.
- snake-plant, monstera and fiddle-leaf-fig winter rest is general house-plant advice.

Scripts: `scripts/sources/`.

# 🔎️ verify-3: habitat values checked against opened pages

## What
- Group 4 (11 conifers and evergreen shrubs): sizes, colours, pH, elevation, rain (atlas cedar) corrected; observations added (larch needle flush and fall, spruce cones, spruce and pine May shoot, cedar cones breaking).
- Groups 3 and 5 (23 plants): sizes, colours, pH, spacing, elevation corrected where a page was readable.
- One trigger tuned: european-larch needle-flush `sumK` 45 → 28 (Berlin began day 118, outside the read window). `chillDays` and `chill` triggers untouched.
- Scripts: `scripts/verify-3/{kit,group4,groups35}.py`.

## Proof
`node 🔨️modules/🌸️phenology/🩺️check/🟦️.ts --quiet`: 67 plants, 67 pass, 0 fail.

## Observations added
| asset: stage | days | url | page says |
| --- | --- | --- | --- |
| larch needle-flush Frankfurt, Berlin | 80-115 | https://beobachtungen.dwd.de/ankonda/docs/Deutschland_Kalender.pdf, https://www.phenowatch.at/aktuell/was-gibt-es-neues/monatsrueckblick-april-2025 | phase of Erstfrühling (days 86-115 by the DWD clock); Austria 1991-2020 mean 3 April (29 March 2025 was 5 days early). Lower bound mine |
| larch needle-fall Frankfurt, Berlin | 309-345 | DWD calendar; https://ehrensache.jetzt/sites/default/files/pdf/DWD_Phaeno_Flyer_2022_2.pdf | phase of phenological winter; winter lasts 101 days, so it starts about day 309. Upper bound mine |
| spruce cones-ripe Frankfurt, Berlin | 244-334 | https://www.lwf.bayern.de/mam/cms04/boden-klima/dateien/w80_aas__die_fichte__picea_abies___verwandtschaft__morphologie_und_%C3%96kologie.pdf | ripe, light brown, in autumn of the flowering year |
| spruce new-shoots, pine candles Berlin | 116-146 | DWD calendar + clock | May shoot of both is a Vollfrühling phase |
| atlas-cedar cones-breaking Rome | 274-365 | https://pfaf.org/user/Plant.aspx?LatinName=Cedrus+atlantica | seeds ripen October to December (general page, not Rome) |

## Group 4: values checked
NC = https://plants.ces.ncsu.edu/plants/<name>/, GD = https://www.conifers.org/<…>.php, PF = https://pfaf.org/user/Plant.aspx?LatinName=<name>, TF = https://temperate.theferns.info/plant/<name>, WD = https://de.wikipedia.org/wiki/<title>.
| asset | value now | page | says |
| --- | --- | --- | --- |
| larch | elevation 100-2500; cones 2.5-4 cm | GD pi/Larix_decidua | (600-)1000-2200(-2500) m; cones 2.5-4 cm; pollen cones 5-10 mm |
| larch | -40 kept | WD Europäische Lärche | tolerates -40 °C (PF: zones 3-6) |
| spruce | pH 4-6 | PF, TF | prefers 4 to 6 |
| spruce | pollen cones 1.5-3 cm, female 2-5 cm, ripe cones light brown | LWF Wissen 80 | those sizes and colour |
| spruce, pine | -45.6 kept | NC | zone 2a |
| pine | pH 4-7; elevation to 2400; pollen cones 8-12 mm yellow | TF, GD pi/Pinus_sylvestris | chlorotic above 6.5; to 2400 m in Spain; 8-12 mm |
| stone pine | ripe cones chestnut brown | GD pi/Pinus_pinea | shiny chestnut brown, 8-12(15) cm |
| atlas cedar | rain 400-2000; pollen cones 3-4 cm rosy yellow | PF, GD pi/Cedrus_atlantica | under 40 to 200 cm rain; 3-4 cm; native 1000-2000 mm |
| cypress | cones 2-3 cm; elevation to 1700 | GD cu/Cupressus_sempervirens, TF | 2-3 cm; up to 1700 m |
| yew | needles 1.5-3.5 cm; pollen cones 4-5 mm | WD Europäische Eibe, GD ta/Taxus_baccata | as given |
| dawn redwood | cones 1.8-2.5 cm | WD Urweltmammutbaum | 1.8-2.5 cm; autumn pink to copper brown |
| boxwood | pH 5.5-8; elevation to 2000 | PF, TF, WD Buchsbaum | 5.5-7.4, very alkaline tolerated; Olympus 2000 m |
| privet | elevation to 1500 | WD Gewöhnlicher Liguster | to about 1500 m (Valais, Caucasus) |
| cherry laurel | drupes 8-14 mm | WD Lorbeerkirsche | 8-14 mm, green-red-black |

## Groups 3 and 5: values changed
| asset | value now | page | says |
| --- | --- | --- | --- |
| apple | flowers 3-4 cm | NC malus-domestica | 1 to 1.5 in (its attribute field says 1-3 in) |
| saucer magnolia | leaves 8-15 cm; fruit cones 5 cm | NC magnolia-x-soulangeana | 3-6 in; 2 in |
| hawthorn | leaves 4-7 cm; red anthers | WD Eingriffeliger Weißdorn | 5-7 cm, red anthers |
| lilac | leaves 7-15 cm; capsules 1-2 cm | NC syringa-vulgaris | 3-6 in; 3/4 in |
| hydrangea | pH 4.5-7.5 | NC hydrangea-macrophylla | pink flowers on alkaline soil (bound mine) |
| rhododendron | trusses 6-15 flowers | NC rhododendron-ponticum | 6-15 |
| wisteria | pH 5.5-7.5 | NC wisteria-sinensis | prefers slightly acid |
| olive | leaves 3-8 cm | NC olea-europaea | 1-3 in |
| fig | leaves 12-25 cm; figs 4-8 cm; pH 6-7.5 | NC ficus-carica | 5-10 in; 2-4 in; no alkaline soils |
| lavender | spikes 2-8 cm; spacing 0.6 m | NC lavandula-angustifolia | 0.7-3 in; 2-3 ft wide |
| rosemary | leaves 1.5-2.5 cm; pH 5.5-8.5; spacing 1 m | NC salvia-rosmarinus, PF | under 1 in; slightly acid; 3-4 ft wide |
| windmill palm | panicles 40-60 cm; spacing 2 m | NC trachycarpus-fortunei | to 2 ft; 4-6 ft wide |
| date palm | fronds 4-6 m; dates 3-6 cm; pH 7-9 | https://en.wikipedia.org/wiki/Date_palm | 4-6 m; 3-7 cm; soil pH 8-11 |
| banana | leaves to 2 m; bracts reddish brown to purple | NC musa-basjoo | 6 ft; those colours |
| saguaro | flowers 9-12 cm long; fruit 6-9 cm ruby red; elevation 0-1500 | https://en.wikipedia.org/wiki/Saguaro | as given |
| yucca | leaves 30-75 cm; panicles 60-90; spacing 5 m | NC yucca-elephantipes | 12-18 in; stalks 2-3 ft; 15-25 ft wide |

Checked and left unchanged within the page's range: crab apple, rowan, agave (NC), prickly pear (Wikipedia: at least 200 mm rain).

## Disagreements
- Stone pine pollination: PFAF says May to June, the engine starts day 107 at Rome. The page is a general British one, so no observation was made from it.
- Atlas cedar pollen: autumn (Wikipedia, PFAF "flowers in September") against spring/summer implied by the Gymnosperm Database.
- Rhododendron ponticum leaves: NC says 4-10 cm, the file keeps 10-18 cm (one page, probably a small form).
- Spruce flowering: LWF says late April to May; the existing window (May to June, Wikipedia) was kept and also passes.

## Still recalled or authored (no readable page)
- All files: `warmthK`, `chillDays`, `warmestMonthC`, `limitC`, trigger thresholds, planting temperatures and depths; `precipitationMm` except atlas cedar.
- Sizes not named above (shoot lengths, bud sizes, young leaf sizes), most elevation and pH values of groups 3 and 5, grapevine and shrub-rose spacing.
- Stone pine and Italian cypress still lack a second-season observation beyond the existing one.

## Source flag
Groups 3 and 5 stay `authored-estimate`: the climate envelope is unread. Group 4 keeps the `literature` set by botany-4, although its envelope is equally unread; the coordinator may want one rule.

## Pages that failed
JRC European Atlas (service unavailable), FEIS (403), Missouri Botanical Garden (certificate), DWD observer handbook and PIK report 78 (over 10 MB), NC pages for hawthorn, date palm, tree fern, saguaro, prickly pear (404).

## Follow-up
`🍂️season` drawings were not compared with the new sizes (cypress cones 2-3 cm, magnolia fruit 5 cm, apple flowers 3-4 cm).

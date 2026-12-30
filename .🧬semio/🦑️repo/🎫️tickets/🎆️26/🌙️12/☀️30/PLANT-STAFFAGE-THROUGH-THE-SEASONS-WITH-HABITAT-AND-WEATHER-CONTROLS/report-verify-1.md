# 🔎️ verify-1: eleven habitat files checked against opened pages

## What

The observations, references, some limits and five native rings of the eleven `🌱️habitat/🔣️.json` files were redone. **The JSON is now the source.** `scripts/botany-1/first.py` and `second.py` would overwrite these corrections; do not run them. `scripts/verify-1/apply.py` records the edits (run with the vegetation folder as argument). Stage ids are unchanged.

All earlier references that were not opened are gone (DWD CDC folder, PEP725, Murray 1989, Caudullo 2017, the European Atlas chapters, MoBot, POWO, the books, the journal reviews, USA-NPN). Not one earlier observation window was kept as recalled.

## Proof

- Habitat check: 11 pass, 0 fail (34 observations).
- `scripts/botany-1/check.py` (jsonschema, shapely rings, stage and reference ids): 11 OK.
- Station ids changed in the station catalogue during this work (`frankfurt` → `frankfurt-am-main`, `london-heathrow` → `london`). Other habitat files may still carry the old ids.

## Observations

Days of the year. PDFs were fetched and their text extracted locally with PDFKit.

Sources (url):

- H = https://uni-giessen.de/resolveuid/7dc0949f389140cc84053777f40eb960 (Hessen, stations below 200 m, mean 1991-2010; used for Frankfurt ±12 days)
- A22 / A25 / S24 = naturescalendar.woodlandtrust.org.uk/media/2647/autumn-2022.pdf, /2870/nc-autumn-analysis-2026_for-web.pdf, /2762/cp01657-nc-spring-analysis-v3.pdf
- NC-x = naturescalendar.woodlandtrust.org.uk/what-we-record-and-why/species-we-record/trees/{ash,sycamore,maple field…}/first-leaf (field maple: `field-maple/first-leaf/`)

| asset | station, stage | window | source | what the page says |
|---|---|---|---|---|
| common-ash | frankfurt flowering / leaf-out | 100-124 / 110-134 | H | 112 / 122 |
| common-ash | london leaf-out | 105-145 | NC ash | mid April to late May (UK) |
| common-ash | london leaf-colour | 263-297 | A22 | UK first tinting 4 October 2022 |
| japanese-cherry | frankfurt flowering | 95-120 | bonn.de/bonn-erleben/besichtigen-entdecken/kirschbluete.php | Bonn Kanzan bloom about mid April (proxy, 150 km away) |
| japanese-cherry | tokyo flowering | 94-115 | nps.gov/subjects/cherryblossom/types-of-trees.htm + data.jma.go.jp/tokyo/shosai/news/pdf/2026/sakuramankai2026.pdf | Kwanzan two weeks after Yoshino; Tokyo Yoshino full bloom normal 31 March (derived) |
| european-beech | frankfurt leaf-out / autumn-colour | 99-123 / 275-299 | H | 111 / 287 |
| european-beech | london leaf-fall | 271-320 | A25 | UK first leaf fall 8 October 2025, an early year; widened |
| english-oak | frankfurt flowering / fruit-ripe / autumn-colour | 105-129 / 250-276 / 280-304 | H | leaf unfolding 117, ripe acorns 262, colour 292 |
| english-oak | london autumn-colour | 262-304 | A22 | UK first tinting 3 October 2022 |
| norway-maple | frankfurt flowering | 83-107 | H | 95 |
| norway-maple | oslo leaf-fall | 274-298 | en.wikipedia.org/wiki/Acer_platanoides | leaf drop from the second week of October in Scandinavia |
| field-maple | frankfurt flowering | 105-135 | lwf.bayern.de … w77_der_feldahorn_verwandtschaft_morphologie_bf_gesch.pdf | mid April to mid May, with leaf-out |
| field-maple | london leaf-out | 84-128 | NC field maple | late March to early May (UK) |
| field-maple | london leaf-fall | 271-318 | A25 | UK first leaf fall 13 October 2025; widened |
| sycamore-maple | london and edinburgh leaf-out | 84-128 | NC sycamore | late March to early May (UK-wide) |
| sycamore-maple | london flowering | 121-181 | en.wikipedia.org/wiki/Acer_pseudoplatanus | May or June in the British Isles |
| japanese-maple | tokyo autumn-colour | 320-344 | data.jma.go.jp/sakura/data/phn_014.html | Tokyo maple; normal 28 November, derived from date and anomaly |
| japanese-maple | frankfurt flowering | 60-151 | plants.ces.ncsu.edu/plants/acer-palmatum/ | only "spring"; weak |
| horse-chestnut | frankfurt leaf-out / flowering / fruit-ripe / autumn-colour | 89-113 / 110-134 / 251-275 / 263-287 | H | 101 / 122 / 263 / 275 |
| horse-chestnut | london leaf-out | 82-113 | S24 | UK first leaf 30 March 2024, 16 days before the 2001 benchmark |
| red-oak | atlanta flowering / fruit-ripe | 75-151 / 232-304 | dendro.cnre.vt.edu/DENDROLOGY/USDAFSSilvics/38.pdf | flowers April or May; acorns late August to late October (range-wide) |
| red-oak | frankfurt flowering | 115-151 | uni-muenster.de/KleineBaumschule/roteiche.html | flowers in May with leaf-out |
| small-leaved-lime | frankfurt leaf-out / flowering / autumn-colour | 115-135 / 172-196 / 280-304 | nw-fva.de … BDJ_2016_Winterlinde_HJArndt_online.pdf | leaves early May; flowers end June to mid July; yellow late October |

## Retuned triggers

| asset, stage | before → after |
|---|---|
| common-ash flowering | warmth 75 → 95 K |
| japanese-cherry flowering | warmth 150 → 195 K |
| sycamore-maple flowering | after 12 → 18 days |
| horse-chestnut fruit-ripe | warmth 1350 → 1440 K |
| small-leaved-lime leaf-out | warmth 180 → 200 K |
| red-oak fruit-ripe | added day length < 13 h (Atlanta ripened in July) |

## Limits

`hardinessC` = lower edge of the zone on the opened page (NC State `plants.ces.ncsu.edu/plants/<species>/`).

| asset | zones read | value |
|---|---|---|
| common-ash | 5-8 (pfaf.org/user/Plant.aspx?LatinName=Fraxinus+excelsior; NC State 404) | -28.9 |
| japanese-cherry | 5a-8b (species, not 'Kanzan') | -28.9 |
| european-beech | 4a-7b | -28.9 → **-34.4** |
| english-oak | 5a-8b | -34.4 → **-28.9** |
| norway-maple | 3a-7b | -40 |
| field-maple | 5a-8b | -28.9 |
| sycamore-maple | 4a-7b | -34.4 |
| japanese-maple | 5a-8b | -28.9 |
| horse-chestnut | 4a-7b | -34.4 |
| red-oak | 4a-8b | -34.4 |
| small-leaved-lime | 3b-7b | -40 → **-37.2** |

Other values with a page: ash soil pH floor 5.5 → 4.5 (EUFORGEN, PFAF); red-oak upper rain 2000 → 2030 mm and elevation 1700 → 1680 m (Silvics); Kanzan petals 20–50 → 20–30 (NC State).

**Recalled (no page):** `chillDays`, `warmthK`, `warmestMonthC`, `limitC`, all `precipitationMm` (except red-oak upper), the remaining site values, spacing, planting temperatures and depths, stage descriptions (other than the petal count), and every trigger number.

## Regions

Compared with worded range descriptions by point-in-ring tests. No distribution map was read and the rings are still hand-drawn.

| asset | source | result |
|---|---|---|
| common-ash | euforgen.org/species/fraxinus-excelsior, en.wikipedia.org/wiki/Fraxinus_excelsior | agrees (Ireland to Alborz, Trondheim to N Greece) |
| japanese-cherry | Wikipedia Prunus 'Kanzan', NC State | cultivar, no native ring |
| european-beech | en.wikipedia.org/wiki/Fagus_sylvatica | added Sicily mountains and NW Turkey |
| english-oak | EUFORGEN, NC State, Wikipedia | agrees; origin text no longer claims "to the Urals" (no page read says so) |
| norway-maple | euforgen.org/species/acer-platanoides | extended to S Finland and the Urals; UK, Denmark, W France, Netherlands stay outside |
| field-maple | LWF Wissen 77, Wikipedia | agrees |
| sycamore-maple | Wikipedia, EUFORGEN | ring is narrower than Wikipedia's country list (no Netherlands or Lithuania); left, the sources differ |
| japanese-maple | NC State | Japan, SE Korea, E China agree; Mongolia and SE Russia from that list not drawn |
| horse-chestnut | en.wikipedia.org/wiki/Aesculus_hippocastanum | agrees (Albania, Bulgaria, Greece, N Macedonia) |
| red-oak | Silvics, Wikipedia | extended west to Oklahoma |
| small-leaved-lime | LWF Wissen 78 (lwf.bayern.de … w78_winterlinde_verwandtschaft_morphologie_oekologie.pdf) | extended to S Finland |

## Open points

- No readable autumn date for japanese-cherry and sycamore-maple. Spring for japanese-maple is only "spring".
- No warmer or colder station for small-leaved-lime.
- UK values are national averages, partly single years; Hessen values are regional means. Station-exact DWD or PEP725 means need a data download, which this work did not do.
- Tokyo rates japanese-cherry "marginal" (warmest month 27 of at most 27 °C), although it is at home there; the upper limit is recalled.
- Field-maple soil: NC State says acid, EUFORGEN says calcareous; the European source was kept.

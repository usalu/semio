# 🏁️ Finisher r1: evergreens and garden shrubs

Successor of q1. Generators: `scripts/q1/<plant>.ts` (asset, renditions, then season), helpers in `scripts/r1/`:

| File | What |
|---|---|
| `make.sh <plant> q1/<plant>.ts` | runs the generators on a shadow copy of the plant folder, validates it, copies it live only with 0 issues |
| `look.sh <plant> [ABC]` | proof with check, then the sheets stacked for the eye |
| `print.ts <plant…>` | every print violation of the realistic drawings at 1:50, 1:100, 1:200 (`why.ts` names only the first per scale) |
| `calm.sh` | waits for memory pressure level 1; a script the memory warden stopped waits again, at most six times |
| `restyle.ts` | redraws the five renditions from the same solids as the asset, so the seasons act on them |
| `dress.ts`, `mass.ts` | leaves and sprays as flat lofts on the skin of crown masses; fitting masses into the declared size |

Slip: my first validation run and one small script started while the pressure level was 2; from then on everything goes through `calm.sh`. One invalid privet asset was live for a few minutes at about 17:50, before `make.sh` existed.

| `tidy.ts` | writes number arrays on one line again, as the catalog had them (hornbeam asset 31.5 to 6.7 MB, content unchanged) |

## State, 30 December 2026, 20:15

All ten: `validate.ts` 0 issues, `proof.sh ABC check` 0 rule findings, 0 detached, 0 refused tiles in the last run, no pen under 0.1 mm in the assets, 0 print violations of the realistic drawings at 1:50, 1:100, 1:200. The print check was `r1/print.ts`, not `why.ts`: the same `measureSuitability` call, realistic only. The print violations of the five styles were not looked at.

| Plant | What changed | Still not perfect |
|---|---|---|
| privet-hedge | one wall without notches; winter and leafing-out show clipped twigwork in the faces without the black summer sprays; yellow and bronze shoot ends instead of discs; five renditions redrawn | all summer stages alike except panicles and berries on top; faint panel seams in the axonometric; stem lines meet at a hard angle in the winter front view |
| lavender-bush | denser fringe over a smaller core; clipped shoots shrink instead of vanishing; manga without flower bars and band | black dashed arc of the core between the shoots (engine line written); axonometric still bristly; snow cap has a straight lower edge |
| rosemary-bush | stray straight lines gone, irregular needles, flowers and calyces apart, snow along the shoots | flowers are round knots |
| hosta-clump | scapes run through in every stage; snow lies on the ground; slivers print | three storeys of leaves with stalks between them; renditions not redrawn |
| boxwood-ball | single small leaves instead of stamped sprigs; hatched core gone; renditions redrawn | leaves end a little inside the rim |
| hornbeam-hedge | three stray lens lines removed, otherwise as q1 left it | cut twig ends stand as grey bars in the top edge; leaf discs at 1:200; old renditions |
| english-yew | one dark body under some 560 nodding feathery sprays; arils, pollen and young shoots sit on the sprays; two-tone split gone at every scale | sprays look fern-like close up; aquarell shows the round masses |
| cherry-laurel | whorls of big leaves, those in the light shining; candles, fruit and shoots kept | few whorls drawn in plan; stems green in two 1:500 stages (known engine fault) |
| italian-cypress | one flame of upright tongues, light side and dark side, one point | manga light patches read as drops; snow as loose flecks |
| olive-tree | twenty-one separate cushions with sky and limbs between, silver shoots, stem of six wound strands | dark cushions still show between the shoots; olives hard to see in fruit-green; snow lies as white discs; in the renditions the leader breaks off above the fork |

Solids at 1:50 beyond the asset's own exceed the 900 of the brief in several stages (olive fruit-green about 1400, laurel up to about 1000, yew arils-ripe about 1000, privet leafing-out about 1000); no tile was refused for it. No new blind test with strangers was made: "recognisable" is my own eye.

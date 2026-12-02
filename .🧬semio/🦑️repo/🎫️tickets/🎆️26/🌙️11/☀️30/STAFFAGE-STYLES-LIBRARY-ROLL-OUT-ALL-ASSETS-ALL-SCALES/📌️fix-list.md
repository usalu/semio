# 📌️ Fix List (done in the final fix pass per style)

## Goofy
- [x] Human groups 01–03 use the 1:500 small-figure pen and hull. All 15 styled volumes and 14 eligible drawings were checked. [Small-figure review](🧾️goofy/01-03-small-ink.md)
- [x] At 1:50, the car’s bonnet, hatch and hatch glass follow their hinges. The chair’s tilted plan now matches its posed 3D projection within 0.2%. [Targeted review](🧾️goofy/targeted-final-pass.md)
- [x] In the seated pose, the cat's tail and hocks clear the floor by 0.1–0.2 mm across all four scales. [Contact and face review](🧾️goofy/final-contact-and-face.md)
- [x] In the doctor's front reading pose, the smile clears the clipboard and hands. The scooter kick-off shoe follows the toe bone and matches the reference floor height within 1.6 mm at every scale. [Contact and face review](🧾️goofy/final-contact-and-face.md)
- [x] The cyclist, e-scooter rider and knitter were visually reviewed in elevation, front and plan at 1:100. [Contact and face review](🧾️goofy/final-contact-and-face.md)
- [x] The jogger’s 1:500 front and plan differ from Realistic by 16.8% in the default pose and 16.4% in the sampled clip, within the 25% Goofy envelope. Styled 2D and 3D agree within 0.3%. [Targeted review](🧾️goofy/targeted-final-pass.md)

- [x] At 1:200, the cane and bow keep visible cream centres. The larger violin body and scroll improve instrument legibility. At some low viewpoints, the arms and bow still overlap the instrument. [Targeted review](🧾️goofy/targeted-final-pass.md)

## Manga
- [x] The apple tree uses asymmetric, overlapping sprays and stemmed fruit clusters at 1:50, 1:100 and 1:200. The review inspected the default pose and breeze animation at all four scales. [Apple-tree review](🧾️manga/apple-crown-final.md)

## Retro
- [x] Ocher hands and limbs now separate the doctor, dancer and jogger in the unlit body and sampled poses.
- [x] City car has closed, recessed wheel wells at 1:50, 1:100 and 1:200.

- [x] Depth-buffered proofs show the 1:500 exchanger flap and collars clearly in both reviewed poses. [Retro final verification](🧾️retro/final-pass.md)

## Futuristic
- [x] At 1:500, the 75 current humanoid volumes use a 0.04 mm hull. The 74 eligible drawings use 0.04 mm body pens and 0.03 mm detail pens. Native light and dark stage and actual-size raster proofs passed. [Figure review](🧾️futuristic/final-pass-figures.md)
- [x] Human group 01 uses individually tapered helmet and chest panels at all four scales. Front and plan facets passed visual and native checks. [Figure review](🧾️futuristic/final-pass-figures.md)

- [x] The dancer, jogger, leaning person and elder with cane now stay within the 6% envelope across their named poses at every scale. The elder and leaning person use the authored finger joints at eligible scales. All 14 targeted native comparisons passed. [Figure review](🧾️futuristic/final-pass-figures.md)

## Aquarell
- [x] The hatch and glazing follow the hinge. In the front view, the open hatch’s 2D and 3D silhouettes agree within 1.2% at all four scales. [City-car hatch review](🧾️aquarell/city-car-hatch.md)
- [x] At 1:500, the adult’s wrist-bound hand washes extend through the fanning clip. At 1.50 s the forward plan edge is 2.70% short, down from 13.08%. [Standing adult fanning review](🧾️aquarell/standing-adult-fanning.md)
- [x] At 1:500, the cyclist, e-scooter rider and knitter have separate shoulder, elbow and wrist bindings. The maximum arm-only edge differences fell to 51.8, 52.0 and 46.9 mm respectively. [Coarse arm review](🧾️aquarell/coarse-arm-bindings.md)
- [x] Ground washes are paper marks in the 2D style. The 3D scale rules preserve the body's ground contacts and bounds. [Aquarell scale rules](🎚️aquarell-scale-rules.md)

## Engine
- [x] The stage, axonometric view and 3D exports use the per-figure hull width where specified. The model, GLB and depiction tests cover the override. [Engine hull verification](🧾️engine-hull-report.md)

## All styles (audit-1)
- [x] Missing 3D-only scales: `domestic-cat` volumes 500 (manga, futuristic); `kneeling-gardener` volumes 200 and 500 (futuristic, retro) where the asset has volumes but no 2D drawing.
- [x] `person-checking-watch` at 1:500. Goofy rest volume envelope fell from 28.3% to 23.0%. The Futuristic elevation deviation fell from 6.1% to 3.04%.
- [x] In the Futuristic watch-checking pose at 1:500, front and plan silhouettes now differ from the realistic figure by 4.0% and 4.1%. Styled 2D and 3D agree within 0.7%, and the 3D posed envelope stays within 3.9% on all axes. [Verification](🧾️futuristic/volume-only-and-watch.md)
- [x] Goofy `04-humans` and retro `06-humans`: files complete but the workers stopped before their report and `done` mark; review, report, mark done.

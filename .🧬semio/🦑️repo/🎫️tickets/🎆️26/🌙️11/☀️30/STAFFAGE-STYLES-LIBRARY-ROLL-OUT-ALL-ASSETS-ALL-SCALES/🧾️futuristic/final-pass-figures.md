# Futuristic figure final pass

## Paper weight and stage hull at 1:500

All 75 existing humanoid volumes have a 0.04 mm outline. The 74 eligible drawings use 0.04 mm body pens and 0.03 mm detail pens. The kneeling gardener has a volume alone at this scale. The Futuristic style registry retains its 0.18 mm default. The ticket scale rules and original author inputs record the figure treatment.

The native stage model was evaluated in light and dark. The three compared hull widths of 0.18, 0.08 and 0.04 mm produce model-space shell offsets of 0.09, 0.04 and 0.02 m. The selected width preserves a navy core under the dark-theme cyan contour. In front view the basketball separates from its carrier’s forearm and the barista’s forearms stay distinct from the apron. The small child retains a narrower upright profile. At 600 dpi the chosen body and detail are respectively 0.94 and 0.71 pixels. The original 0.18 mm hull corresponds to 4.25 pixels. The proof scales the native viewBox to its declared millimetres and rounds to the nearest device pixel. No physical printer was used.

| Front proof | Height including 0.4 mm margins | 600 dpi raster, light and dark |
| --- | ---: | ---: |
| Standing adult | 3.8330 mm | 63 × 91 px |
| Barista | 3.7748 mm | 59 × 89 px |
| Basketball player | 4.0908 mm | 80 × 97 px |
| Child on kick scooter | 3.0880 mm | 54 × 73 px |
| Construction worker with shovel | 3.8845 mm | 65 × 92 px |
| Courier with hand truck | 4.0200 mm | 65 × 95 px |

## Helmet and chest panels in group 01

Each person has individual tapered helmet and chest cross sections at all four scales. Front and plan facets narrow the crowns and articulate the chest side planes. The separate builder and courier brims and the basketball player’s weighted torso are retained. The barista’s 1:500 torso depth was refined against both rest bounds and the posed plan. Native comparisons use the default pose at 1:50, 1:200 and 1:500 and the default clip at 0.35 seconds at 1:100. Elevation, front, plan and opposing axonometric views were inspected. Both stage themes were evaluated again at 1:500 for all five.

| Maximum over four scales | Rest 3D | Posed 3D | Styled drawing vs volume | Realistic drawing vs volume |
| --- | ---: | ---: | ---: | ---: |
| Barista | 3.8% | 2.8% | 4.2% | 2.2% |
| Basketball player | 1.4% | 3.1% | 0.1% | 3.3% |
| Child on kick scooter | 1.8% | 1.2% | 0.3% | 1.2% |
| Construction worker with shovel | 2.1% | 3.1% | 0.3% | 3.1% |
| Courier with hand truck | 1.2% | 1.2% | 1.4% | 1.2% |

The filtered catalog checker validated 75 humanoid renditions, 298 eligible drawings and 75 manifest rows with zero problems. All twenty group 01 native cases passed the volume and rendition validators. Reproducible inputs are figure-panels.ts, figure-hull-proof.ts, figure-hull-sheet.ts and figure-paper.ts under the ticket’s Futuristic authoring directory.

## Group 02 and 03 alternate pose audit

Independent evaluation of every available pose and each of the three drawings confirmed the following worst deviations from the Realistic posed drawings. All four original assets pass rendition validation. These baseline readings precede the repairs below.

| Figure | 1:50 | 1:100 | 1:200 | 1:500 |
| --- | ---: | ---: | ---: | ---: |
| Dancer | 8.2% | 8.1% | 3.6% | 7.1% |
| Jogger | 3.3% | 3.3% | 3.9% | 8.1% |
| Leaning person | 9.4% | 10.4% | 7.7% | 7.3% |
| Elderly person with cane | 4.8% | 4.8% | 4.8% | 8.1% |

The dancer exceeds 6% in the relevé-first plan, the jogger in stretch-stand plan and the elderly person in cane-planted plan. The leaning figure exceeds at all four scales; pushing-off is worst at three scales and leaning-arms-folded front is worst at 1:200. The elderly and leaning figures each bind both finger plates and thumbs to the hands at 1:50. Realistic binds the phalanges to distinct thumb, index, middle, ring and little finger chains on both sides.

## Alternate-pose repairs and verification

The dancer’s shorts and forearm, jogger’s upper arm and elderly person’s jacket and forearm were reshaped. The leaning figure now carries its handset in the right hand at all scales. Shorter palm plates at 1:100 and 1:200 keep the folded arms within the projected silhouette. The 1:500 humanoid hull remains 0.04 mm.

| Worst styled drawing vs Realistic across every named pose | 1:50 | 1:100 | 1:200 | 1:500 |
| --- | ---: | ---: | ---: | ---: |
| Dancer | 4.4% | 4.5% | 3.6% | 4.0% |
| Jogger | 3.3% | 3.3% | 3.9% | 5.3% |
| Leaning person | 4.9% | 5.3% | 4.6% | 5.2% |
| Elderly person with cane | 4.8% | 4.8% | 4.8% | 4.4% |

The elderly hands now follow 30, 24 and 8 authored finger segments at 1:50, 1:100 and 1:200. The leaning person follows 30 segments at 1:50. These are precisely the per-scale Realistic finger bone sets. A ten-degree left middle proximal joint probe moved its downstream drawn tip by 30.2, 29.7 and 46.8 mm for the elderly figure and 20.2 mm for the leaning figure. The opposite hand stayed fixed in all four tests. The figure with the cane has no explicit digit angles in its supplied named poses. The dedicated articulation probe exercises those existing rig joints.

| Native pose proof | Maximum posed 3D deviation | Styled drawing vs volume | Realistic drawing vs volume |
| --- | ---: | ---: | ---: |
| dancer-100-releve-first | 3.8% | 0.4% | 4.5% |
| dancer-50-releve-first | 3.8% | 0.0% | 4.4% |
| dancer-500-releve-first | 5.4% | 1.0% | 5.0% |
| elderly-with-cane-100-cane-planted | 3.7% | 0.0% | 4.8% |
| elderly-with-cane-200-cane-planted | 3.9% | 0.0% | 4.8% |
| elderly-with-cane-50-cane-planted | 1.9% | 0.0% | 4.8% |
| elderly-with-cane-500-cane-planted | 3.5% | 0.0% | 3.5% |
| jogger-500-stretch-stand | 4.3% | 0.5% | 5.2% |
| leaning-person-100-leaning-arms-folded | 3.0% | 0.0% | 5.3% |
| leaning-person-100-pushing-off | 2.6% | 0.1% | 3.0% |
| leaning-person-200-leaning-arms-folded | 3.3% | 0.5% | 2.3% |
| leaning-person-200-pushing-off | 1.7% | 0.1% | 1.7% |
| leaning-person-50-pushing-off | 1.7% | 0.1% | 1.7% |
| leaning-person-500-pushing-off | 5.1% | 0.2% | 5.0% |

All fourteen native cases passed. In the reviewed sheets the dancer’s raised arms surround open space, the cane extends past the coat, the jogger’s hands and bent arms remain recognizable, and the handset follows the leaning person’s right hand. Reproduce the checks with alternate-poses.ts, review-alt.py, pose-review-sheet.ts and finger-motion.ts in the Futuristic authoring directory.

After the alternate-pose repairs the official filtered validator again passed all 75 humanoid renditions, 298 eligible drawing scales and 75 manifest rows.

The four repaired default clips were rerendered and visually inspected at 1:100 and 0.35 seconds. Posed volume, styled drawing versus volume, and Realistic drawing versus volume respectively measured 3.2%, 0.4%, 2.6% for the dancer’s pirouette, 2.1%, 0.4%, 2.0% for the jogger’s run, 3.7%, 0.0%, 4.3% for cane gait, and 4.1%, 0.8%, 4.0% for the leaning figure’s phone call. Every native volume and rendition validator passed.

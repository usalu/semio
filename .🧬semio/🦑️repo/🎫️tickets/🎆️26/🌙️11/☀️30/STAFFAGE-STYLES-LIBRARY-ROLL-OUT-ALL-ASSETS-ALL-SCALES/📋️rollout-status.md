# 📋️ Styles Roll-Out Status

Completed on 2026-12-01. The 382-asset catalog offers all five styles at every eligible scale. Across the five styles, the rollout produced 7,220 drawings and 7,640 volumes.

## Coverage

| Style | Chunks marked done (of 81) | Renditions with exact scale coverage (of 382) |
|---|---:|---:|
| Goofy | 81 | 382 |
| Aquarell | 81 | 382 |
| Manga | 81 | 382 |
| Futuristic | 81 | 382 |
| Retro | 81 | 382 |
| Total | 405 of 405 | 1,910 of 1,910 |

All 15 chunks carried over from the pause have reports and done marks. Goofy cleared 04–09, Aquarell and Manga cleared 03–05, Futuristic cleared 04–06, and Retro cleared 05–11. Manga and Futuristic now have the missing 1:500 cat volume. Futuristic and Retro have the gardener’s missing 1:200 and 1:500 volumes. The Goofy watch-checking figure’s 1:500 volume and the Futuristic figure’s 1:500 elevation now meet their envelope limits.

The retained reports cover the five style rollouts, including the final volleyball players, balls, courts and net. [Goofy](🧾️goofy/final-pass.md) · [Aquarell](🧾️aquarell/final-pass.md) · [Manga](🧾️manga/final-pass.md) · [Futuristic](🧾️futuristic/final-pass.md) · [Retro](🧾️retro/final-pass.md)

All 23 items on the fix list have verification reports, including the Goofy contact and face corrections, the Manga apple crown, the Futuristic figure stage and alternate poses, and the Aquarell hatch and articulation. [Fix list](📌️fix-list.md)

## Verification

- The strict `--require-complete --validate` gate passed all 1,910 renditions, 7,220 eligible drawing scales, 382 manifest rows and 405 reviewed chunks. The native volume checker passed all 1,910 files.
- Ajv independently validated all 1,910 rendition documents. The geometry audit compared 22,920 same-asset, same-scale pairs and found distinct whole-body signatures in each pair. [Geometry audit](🧾️authored-body-audit.md)
- The SHA-256 fingerprint of the 2,299 catalog files matched before and after the final checks. The longest rendition path used 158 UTF-16 code units and the longest ticket path observed during the rollout used 225.
- The style-scales, style-schema and model-batch suites passed 24, 88 and 11 cases respectively. The Python rollout suite passed six tests. Ajv agreed on six exact coverage, four queue claim and six manifest scope cases. [Model batch](🧾️model-batch-verification.md) · [Manifest scope](🧾️manifest-scope-check.md)

The fleet test runner now forwards the requested test level through its closed schema. Its checkout-test suite passed all 33 cases. [Fleet test-level report](🧾️fleet-test-level.md)

The shared preview produces four exact-scale mesh views and a browser-free contact sheet for volume-only scales. The Manga cat passed at 1:500 with the browser disabled and produced all three silhouette overlays at 1:50. Native models reproduced the expected body and default pose in four sampled volume-only cases. [Preview proof](🧾️volume-only-preview-report.md) · [Native model check](🧾️volume-only-native.md)

## Restart inventory

The rollout resumed on 2026-12-01 with GPT 6.2 Astra Medium for handcrafted 2D and 3D modelling. The earlier pause followed the Fable usage limit.

| Style | Chunks marked done | Rendition files | All eligible scales present (of 382) |
|---|---:|---:|---:|
| Goofy | 4 | 31 | 31 |
| Aquarell | 3 | 22 | 22 |
| Manga | 3 | 21 | 20 |
| Futuristic | 4 | 27 | 25 |
| Retro | 5 | 36 | 35 |
| Total | 19 | 137 | 133 of 1,910 |

The restart inventory had 386 style chunks without a done mark and 1,777 style–asset pairs without all eligible scales. The queue included two added chunks for seven volleyball assets.

| Eligible catalog assets | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---:|---:|---:|---:|
| 2D | 382 | 382 | 375 | 305 |
| 3D | 382 | 382 | 382 | 382 |

The six approval assets have their available 2D scales in all five styles. Domestic cat is 3D-only at 1:500. Its Manga and Futuristic 3D files were missing that scale at restart. Futuristic and Retro were also missing 1:200 and 1:500 3D for kneeling gardener, whose 2D is unavailable at those scales.

## Reproduction

The modelling brief and tool commands cover authoring, validation, previews and manifest synchronization. [Modelling brief](🧑‍🎨️rollout-brief.md) · [Tool commands](🧾️tools-ready.md)

The engine reports and first audit retain the original scale and pose evidence. [Scale report](🧾️engine-scales-report.md) · [Hull report](🧾️engine-hull-report.md) · [First audit](🧾️audit-1.md) · [Final pass inventory](🧾️final-pass-inventory.md)

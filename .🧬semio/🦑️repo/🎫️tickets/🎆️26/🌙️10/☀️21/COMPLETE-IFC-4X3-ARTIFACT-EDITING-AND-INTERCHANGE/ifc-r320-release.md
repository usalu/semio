# R320 authored IFC4 material layers and inspector navigation

The IFC4 inspector now follows direct IfcMaterialLayerSetUsage through its layer set and the authored LIST order. The original buildingSMART slab #303 reports #202 Concrete at 200 mm with its source offset of −200 mm. The original semio BIM ceiling #99 reports #38 Plasterboard at 0.0125 m followed by #39 Mineral wool at 0.05 m. The inspector labels the path read-only and shows unresolved units explicitly when the retained project cannot prove a unique supported length unit. The original slab has a rendered preview. The ceiling witness establishes the material structure.

Back now restores keyboard focus to the material row that opened the detail, on its original page. Both the original ceiling and a valid paginated derivative travel through real keyboard navigation, retain exact native STEP and show no axe violations at the 390 px viewport. The same change applies to the shared material inspector independently of edition.

Localized IFC4.3 diagnostics explain why the original two spaces #85 and #135 cannot render from open profile polylines. The generic error remains, no body is added, and the original source is exported unchanged. Previous R318 geometry and draft behavior remains covered by the composed candidate.

Two isolated builds authenticate nine assets, 6,741,925 bytes, pin `cec9a9439b895494921deb2bc27a90c0d2e58dc94ef8b5e132de1742e578fb5c`. The ordinary build and checked-out Pages files independently match this pin.

| Evidence | Managed run |
| --- | --- |
| Combined strict and two-build authentication | `20261230T053131716Z-56262-gfkwh9`, `20261230T053144239Z-56870-4unpyn` |
| Original material, guarded forged write, keyboard return and exact spaces in Chromium | 6 cases and 57 assertions, `20261230T053144239Z-56869-oxj8fp` |
| Original and paginated keyboard return, both visible and axe-clean with exact IFC bytes | 2 cases and 17 assertions, `20261230T053319167Z-61656-ymq60t` |
| Prior keyboard Back behavior reproduced on two cases | `20261230T053037434Z-53715-lplo9j` |
| Stock Firefox 162.0.1, original slab and German layer usage with exact download | `20261230T053355717Z-63712-zvul45` |
| Independent WebIFC confirms both original layer sequences, units and offsets | `20261230T051422837Z-5631-ekeq5h` |
| Both original open spaces, existing generic error and closed-profile control | `20261230T052247676Z-31436-s427ws`, independent WebIFC `20261230T051908120Z-20423-airh7j` |

[Layer validation](ifc4-layer-usage-report.md) · [Open space diagnostics](ifc-open-space-diagnostic-audit.md) · [R318 candidate](ifc-r318-release.md)

The six-path source plan `97ce87d65cf012170560928377139d58ebae00453d71c2d15e3d71c27efffe8d` passed guarded dry run (`20261230T053535312Z-68740-kmj30n`). Its third build on the ordinary R318 source reproduced all nine assets (`20261230T053538989Z-68898-9h4rep`).

The 390 px original and 320 px paginated derivative each kept the restored layer row visible, passed axe, and exported exact IFC in Chromium (`20261230T054045091Z-84063-mzn0sa`). Stock Firefox 162.0.1 at 390 × 844 independently returned focus to original slab layer #202 and kept its box within the viewport after programmatic Back activation. That run also retained the exact native export (`20261230T053811410Z-76414-f4vy9l`).

The exact R320 six-path plan was installed (`20261230T054652756Z-2403-nh47il`). Its ordinary-source assets independently match the pinned candidate (`20261230T054701226Z-2770-kr1gxt`). Installed owner tests passed 5 cases and 54 assertions (`20261230T054706366Z-2960-51nc8f`). Its full 14-slice suite is `20261230T054706368Z-2959-9rkwwz`. Exact stock Firefox also verified both original open-space IDs, localized German explanations and original native IFC bytes (`20261230T054316452Z-91689-p5vaqa`).

The full sweep passed 497 cases and 19,784 assertions across 298 files. The verifier recorded case manifest `d074ec365415576e9499492ea3acc9e44d78c900cd6c22f6f9c196471da88` in `20261230T055750254Z-34255-oeak3p`. The Pages checkout was staged in `20261230T055755831Z-34424-p1feub` and independently verified in `20261230T055806339Z-34763-r1s1wp`. The initial checkout smoke picked up a newly registered R321 forward-paging expectation while exercising R320. Its five other cases passed.

The corrected release-aligned Chromium smoke on the actual Pages checkout passed 6 cases and 59 assertions, covering both layer witnesses, forged write refusal, keyboard Back on the original and the 320 px paginated derivative, and both localized open-space diagnostics with exact native downloads (`20261230T060231163Z-47615-ea6943`). It used a test-only loader to restore R320’s single navigation expectation before the separate R321 forward-paging assertions.

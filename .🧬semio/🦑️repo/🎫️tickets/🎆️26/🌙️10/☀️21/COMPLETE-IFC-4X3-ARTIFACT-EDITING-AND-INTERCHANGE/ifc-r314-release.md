# R314 IFC4 type material and station focus

The R312 composed package failed an existing German 390 × 844 keyboard test. The browser focused the station input, then rounded the nearest scroll position so its bottom edge extended 0.234375 px below the viewport. The original toolbar layout and release both passed. R314 preserves the new toolbar and gives the station and disk-radius inputs a half-rem block scroll margin. In the exact reproduction at 390 × 844, the station input ends at 836.234375 px within the 844 px viewport. Chromium also passed at 320 × 640, 768 × 844 and 1280 × 720, including the desktop inspector's independent scroll container.

R314 includes the private IFC4 type material edit from R312 and the inherited IFC4 occurrence inspection from R313. The bath occurrence #225 exposes the authored Ceramic material at #212, reached through type relation #215, type #214 and material association #213. Open Type retains pending input unless Discard is explicitly chosen. The private type owner authorizes Rename, and the original IFC STEP alone remains the source of the exported bytes.

The two isolated builds and the ordinary source build reproduced the same nine assets, 6,722,749 B, pin `e6fd6f780f50b398fda4e0ba9dab72a5bc4bb1fc0c08041352617127fd72618a`. The exact R314 sweep passed and the package is staged in the local GitHub Pages checkout for the user’s commit and push. The checkout reproduced all nine asset bytes.

| Evidence | Managed run |
| --- | --- |
| R312 failed its 14-slice run on the existing narrow keyboard case | `20261230T044515318Z-24161-rfu1mb` |
| Exact R311 pass and R312 subpixel failure | `20261230T045735505Z-58516-f92qob`, `20261230T045735524Z-58517-fx1056` |
| Scoped CSS A/B 320, 390, 768 and 1280 px | `20261230T045815821Z-60221-hjfqeo`, `20261230T045815832Z-60222-a43zy7`, `20261230T045815834Z-60223-jznj2w`, `20261230T045815824Z-60220-hs3e90` |
| Eight guarded changes, strict source and ordinary package | `20261230T050003425Z-64726-q2mkt3`, `20261230T045858584Z-62067-ygiwbh`, `20261230T050014151Z-65231-bx4u1g` |
| Station and inherited material Chromium acceptance | 15 cases, 57 assertions, `20261230T045915332Z-62721-4dflsp` |
| IFC4 direct type and inherited owner acceptance | 10 cases, 88 assertions, `20261230T050003425Z-64725-ige6xb` |
| Exact stock Firefox 162.0.1, German inherited navigation, Keep, Discard and native rename/Undo | `20261230T050107668Z-67764-1vpnpp` |
| R314 full 14-slice sweep | 459 cases, 19,467 assertions, 283 files, `20261230T050023262Z-65585-9chkzv`, verified `20261230T051040614Z-94689-ukhazj` |
| Pages checkout stage and independent exact bytes | `20261230T051044506Z-94954-52y6j9`, `20261230T051051037Z-95193-yphnz6` |
| Inherited material keyboard and modal, zero axe violations at 320, 768 and 1280 px | `20261230T050353851Z-75990-kuzwj1` |
| Stock Firefox 162.0.1 exact station edit/Undo/Redo | `20261230T050412586Z-76809-vl1vzd` |
| Stock Firefox mobile station focus and scroll geometry, using DOM activation | `20261230T050600421Z-81878-6xi3di` |

The isolated stock Firefox BiDi driver emitted key events without synthesizing a click on either an ordinary control or the station button. The Firefox station focus result uses DOM activation with the actual browser focus and layout. The Chromium keyboard proof uses keyboard activation.

[R312 candidate](ifc-r312-release.md) · [R313 material evidence](ifc-r313-release.md)

The actual Pages checkout passed 19 Chromium cases and 83 assertions covering IFC4 type and inherited material plus station history and keyboard reveal (`20261230T051051038Z-95194-nkr3u8`).

# R300 keeps selected directrix work current during intermediate frames

The R299 full sweep exposed two distinct failures. Its large viewport test counted a restored bitmap as the end of a new paint. The corrected test waits for the authoritative PNG and resets its per-buffer face counter at each clear. It verifies all 129,792 faces, the resulting image and actual picking. The selected directrix failure was a real application defect. Stock Chromium delivered the keyboard click to the enabled control after cancellation, but intermediate frame publication had advanced the shared selection generation and the operation returned a stale selection message. The R297 build passed the same live keyboard trace.

The fix keeps passive intermediate presentation out of generation changes. It clears the authoritative rendered frame as before, so asynchronous picking still requires the exact published frame identity and PNG remains disabled. Camera, model, source and selection invalidation retain their original checks. R300 includes the dense preview and native swept disk radius features from R299.

The exact nine-asset candidate inventory is `3f3c75a3a4b127438adc8df1c5779cdd877ba073b52ba52a591526e3cc824868` and totals 6,655,997 bytes. The single-path source guard is `255ed7507b44c21322a520425927f4a2d92fdf150635a240aee9b7b170d86f84`.

| Evidence | Managed run |
| --- | --- |
| R299 full regression that detected both failures | `20261230T023630620Z-32905-1hdgcm` |
| Exact keyboard traces on R299 and R297 | `20261230T024451303Z-57878-2ivkkh`, `20261230T024451302Z-57879-xbfzxj` |
| Corrected large viewport test on R299 and R297 | `20261230T024104954Z-45609-qrz18e`, `20261230T024219958Z-49674-lkowuk` |
| Exact R297 restoration after detecting the product regression | `20261230T024440873Z-57334-eqb2n9`, `20261230T024600564Z-61759-f8zatt` |
| Exact R300 original and revised directrix tests, large viewport, interim authority and radius editing, 10 cases and 92 assertions | `20261230T024638194Z-63770-5o03g4` |
| Strict TypeScript, two-build authentication and installation | `20261230T024611317Z-62349-3u9fr7`, `20261230T024625187Z-63100-ov6yh0`, `20261230T024722434Z-66121-hd2hyt` |

[R299 feature evidence and performance](ifc-r299-release.md)

## Staged and verified

R300 is staged in the Pages checkout for the user’s commit and push. The two candidate builds, the ordinary source build and the checkout reproduced all nine assets byte for byte.

| Evidence | Managed run |
| --- | --- |
| Ordinary source strict TypeScript and exact package build | `20261230T024742778Z-67146-jnw976`, `20261230T024742834Z-67148-mwk2ch`, `20261230T024842465Z-70468-mzlxg3` |
| Pages stage and separate byte audit | `20261230T025012421Z-75514-8ekpat`, `20261230T025039838Z-76957-foax1x` |
| Stock Firefox 162.0.1 selected centerlines on the original assembly, EN/DE and native byte-exact download | `20261230T024936092Z-73454-zwmeq5` |
| Full R300 regression, 360 cases and 3,391 assertions | `20261230T024742782Z-67147-dpvoya` |

Stock Firefox verified the Cancel-and-Space restart on the authentic assembly with trusted keyboard events in a fresh focused tab (`20261230T025411092Z-88443-9g3l12`). The reused automation tab had lost document focus. A neutral Firefox button probe independently confirmed normal native keyboard activation (`20261230T025219294Z-82660-xlc6wo`). The separate stock Firefox assembly test verified both selected directrices and byte-exact native IFC export.

The corrected package passed all 360 cases and 3,391 assertions across 246 registered files. The full browser batch is `20261230T024742782Z-67147-dpvoya` and the recorded verification is `20261230T025711529Z-97481-dgc16r`.

In a new paired six-trial measurement on the exact R300 package, the same assembly orbit showed its interim image at median 298.6 ms. R297 finished at median 701.8 ms and the full R300 frame finished at 748.4 ms. All six final PNGs were identical (`20261230T025602729Z-93931-a6140h`).

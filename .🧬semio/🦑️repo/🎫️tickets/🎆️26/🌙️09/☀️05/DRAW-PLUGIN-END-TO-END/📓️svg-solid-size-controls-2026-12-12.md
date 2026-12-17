# Solid Raster SVG Size Controls

The ordinary React editor exports under verified component `b2f84991e90131692cd80a90802ef6f62b04ebcc0a2d40bdd5a4b65c8aa7ed8a`. The control imports the same schema-validated flat RGB fixture at explicit dimensions and exports the portable archive plus SVG from a blank drawing. The archive oracle checks every page and every decoded sample. A browser XML parser checks the embedded XLink and Sharp compares every decoded SVG image sample to the original. No clipboard branch runs.

| Square dimensions | Source PNG bytes | Decoded bytes | Durable pages | SVG bytes | SVG download elapsed |
| --- | ---: | ---: | ---: | ---: | ---: |
| 48 | 172 | 9,216 | 1 | 12,884 | 3.408 s |
| 96 | 324 | 36,864 | 1 | 49,860 | 11.204 s |
| 126 | 404 | 63,504 | 1 | 85,462 | 17.456 s |
| 128 | 424 | 65,536 | 2 | 88,182 | 17.878 s |
| 384 | 1,464 | 589,824 | 10 | — | Reached 90 s browser timeout |

Each table entry is one run. The two middle sizes 126 and 128 ran concurrently in isolated contexts, so the timings are observations and do not establish peak throughput. All exported SVG samples matched exactly. The 384 portable archive completed in 210 ms with exact samples. The original noisy 384 PNG also missed the 90 s SVG deadline. The writer emits stored 4,096-byte DEFLATE blocks, so a highly compressed source file still produces output proportional to the decoded dimensions. Crossing the first input page is compatible with a successful SVG export. The data do not distinguish a slow 384 export from an enduring stall above 90 seconds.

The 96 attempt using the large-image fixture stopped at its allowed-dimensions check before import. The 48 viewer-only control ran without the explicit portable environment flag and did not exercise SVG. The rows above come from later dedicated export controls. Report labels are `fresh-svg-subpage-48-export-en`, `fresh-svg-solid-96-export-en`, `fresh-svg-solid-126-export-en`, `fresh-svg-solid-128-export-en`, and `fresh-svg-solid-384-export-en` under `🗑️generated/performance-dec10`.

The 129 control passed in 18.073 s with 89,554 SVG bytes and all 66,564 decoded samples matching. It also crossed the next raster-sample page-tree boundary. The 384 run with a 240-second deadline passed in 148.389 s with 788,426 SVG bytes and all 589,824 decoded samples matching. This classifies the 90-second result as a completion-latency failure for the tested solid image. These two reports are `fresh-svg-solid-129-export-en` and `fresh-svg-solid-384-long-en`. The noisy 384 fixture also passed with a 240-second deadline, taking 154.138 s for the same 788,426-byte SVG output and exact agreement across all 589,824 decoded samples. It ran concurrently with an isolated Arrange browser. Its report is `fresh-svg-noisy-384-long-png-en`.

## 28. 05:25 bundle being written, workers still on the old tools

Scheduler answered: True

| Machine | Takes jobs | Why not / withheld | Free MB | Pressure | Booked MB | Replica service MB | All standing services MB | AI servers (count, MB) | Largest other |
|---|---|---|---|---|---|---|---|---|---|
| g1-m01 | yes | - | record old | ? | ? | ? | ? | 0, 0 | 0 ? |
| g1-m02 | no | no headroom | 4415 | normal | 8976 | 3511 | 4733 | 1, 211 | 2571 ChatGPT |
| g1-m03 | no | no headroom | 4001 | warn | 7182 | 2740 | 3850 | 0, 0 | 3073 gn/T/semio-captured-loaders-501/baeee11cbf8fe0be |
| g1-m06 | no | no headroom | 4596 | normal | 3735 | 3170 | 4250 | 3, 1398 | 2072 ChatGPT |
| g1-m07 | no | no headroom; withholds cargo, run | 4185 | normal | 7982 | 3787 | 4942 | 2, 905 | 2655 ChatGPT |
| g1-m08 | no | no headroom; withholds tools, cargo, run | 4421 | normal | 7730 | 2995 | 4137 | 4, 1232 | 1943 ChatGPT |
| g1-m10 | yes | - | 3816 | warn | 6785 | 2799 | 3882 | 1, 216 | 1959 Claude |
| g1-m11 | no | draining; no headroom | 4900 | normal | 9534 | 2776 | 3805 | 10, 1279 | 2869 ChatGPT |
| g1-m14 | no | draining; no headroom | 8384 | normal | 339 | 2177 | 2957 | 0, 0 | 548 Claude |
| g1-m15 | no | no headroom | 3283 | warn | 9472 | 2537 | 3838 | 5, 4847 | 3462 \040^M💻dev/🧩️catalog/🤖️generated --catalog-targe |
| g1-m16 | no | no headroom | 3901 | normal | 9055 | 3903 | 4980 | 6, 758 | 2418 ChatGPT |
| g1-m17 | yes | - | 6279 | normal | 8874 | 2124 | 3036 | 6, 3127 | 2251 ChatGPT |
| g1-m18 | no | no headroom | 4792 | normal | 6178 | 2946 | 4050 | 0, 0 | 2192 ChatGPT |
| g1-m20 | yes | - | 5684 | normal | 5864 | 3392 | 4271 | 6, 2695 | 1940 ChatGPT |
| g1-m21 | no | no headroom; withholds cargo, run | 4238 | normal | 4004 | 2886 | 3936 | 1, 883 | 3090 ChatGPT |
| g1-m22 | yes | - | 4453 | normal | 5114 | 2838 | 4031 | 8, 3703 | 2966 \040^M💻dev/🧩️catalog/🤖️generated --catalog-targe |
| g1-server | no | no headroom | 13202 | normal | 9941 | 2619 | 5029 | 0, 0 | 6387 Claude |

## 28. 05:35 tools being renewed, with guard, load and use of the bookings

Scheduler answered: True

| Machine | Takes jobs | Why not / withheld | Free MB | Pressure | Guard level, hold | Load, cores | Booked MB | Booked, used of it MB | Replica service MB | All standing services MB | AI servers (count, MB) | Largest other |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| g1-m01 | no | no headroom | record old | ? | ? | [7.95, 5.89, 5.98], 12 | ? | ? | ? | ? | 0, 0 | 0 ? |
| g1-m02 | no | no headroom | 4924 | normal | calm, False | [8.51, 6.7, 7.15], 10 | 9061 | 8694, 6276 | 2356 | 3449 | 0, 0 | 2659 ChatGPT |
| g1-m03 | no | no headroom | 3946 | normal | calm, False | [8.36, 7.47, 7.94], 10 | 7808 | 9776, 495 | 2741 | 3965 | 0, 0 | 3727 gn/T/semio-captured-loaders-501/baeee11cbf8fe0be |
| g1-m06 | no | no headroom; withholds graph, tools, doctor, leases, cache, typecheck, test, cargo, clean, run | 4225 | normal | calm, False | [3.86, 5.27, 5.32], 10 | 5260 | 6563, 4649 | 3025 | 4279 | 3, 1434 | 2113 ChatGPT |
| g1-m07 | no | no headroom; withholds cargo, run | 3813 | warn | guard, True | [12.27, 11.07, 8.48], 10 | 10643 | 10295, 9721 | 2668 | 3778 | 2, 1698 | 2456 ChatGPT |
| g1-m08 | no | no headroom; withholds tools, cargo, run | 3796 | normal | calm, False | [6.77, 6.32, 5.93], 10 | 8258 | 4184, 4233 | 3193 | 4199 | 4, 1315 | 1857 ChatGPT |
| g1-m10 | no | withholds graph, tools, doctor, leases, cache, typecheck, test, cargo, clean, run | 4304 | normal | calm, False | [3.17, 4.68, 6.5], 10 | 5902 | 6741, 4329 | 3462 | 4482 | 2, 414 | 1964 Claude |
| g1-m11 | no | draining (our mark until 15:36: far behind, results unreliable); no headroom | 3952 | warn | guard, True | [4.69, 4.44, 4.97], 10 | 11673 | 11585, 5231 | 2355 | 3451 | 11, 1473 | 2897 ChatGPT |
| g1-m14 | no | draining; no headroom; withholds graph, tools, doctor, leases, cache, typecheck, test, cargo, clean, run | 7518 | normal | calm, False | [2.18, 2.2, 2.24], 10 | 338 | 338, 82 | 2640 | 3453 | 0, 0 | 549 Claude |
| g1-m15 | no | no headroom | 5106 | normal | calm, False | [5.15, 7.2, 8.3], 10 | 6699 | 11023, 7711 | 2502 | 3557 | 5, 5041 | 3682 \040^M💻dev/🧩️catalog/🤖️generated --catalog-targe |
| g1-m16 | no | no headroom | 5154 | normal | calm, False | [3.24, 4.82, 5.72], 10 | 8040 | 7618, 3287 | 4295 | 5350 | 6, 758 | 2438 ChatGPT |
| g1-m17 | no | no headroom | 5124 | normal | calm, False | [3.51, 3.77, 4.23], 10 | 7357 | 8386, 6017 | 3076 | 4195 | 6, 3147 | 2295 ChatGPT |
| g1-m18 | no | no headroom | 3155 | warn | guard, True | [5.59, 7.03, 7.9], 10 | 6694 | 5365, 3883 | 2713 | 3939 | 0, 0 | 3070 05/RASTER-PLUGIN-END-TO-END/site/vite-direct.ts  |
| g1-m20 | no | draining; no headroom | 5184 | normal | calm, False | [3.87, 4.86, 4.98], 10 | 3955 | 4103, 2906 | 3036 | 4006 | 7, 2478 | 1883 ChatGPT |
| g1-m21 | no | withholds cargo, run | 5476 | normal | calm, False | [19.78, 17.32, 13], 10 | 8582 | 7713, 5577 | 2462 | 3570 | 1, 829 | 2490 ChatGPT |
| g1-m22 | yes | - | 3954 | normal | calm, False | [4.96, 4.63, 4.84], 10 | 5134 | 8433, 6850 | 2600 | 3716 | 8, 3783 | 3040 \040^M💻dev/🧩️catalog/🤖️generated --catalog-targe |
| g1-server | yes | - | 11660 | normal | calm, False | [50.01, 56, 59.64], 10 | 11378 | ? | 2296 | 4185 | 0, 0 | 7765 Claude |

## 28. 07:15 after the bundle

Scheduler answered: True

| Machine | Takes jobs | Why not / withheld | Free MB | Pressure | Guard level, hold | Load, cores | Booked MB | Booked, used of it MB | Replica service MB | All standing services MB | AI servers (count, MB) | Largest other |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| g1-m01 | no | draining; no headroom | record old | ? | ? | [7.08, 4.99, 4.2], 12 | ? | ? | ? | ? | 0, 0 | 0 ? |
| g1-m02 | no | draining; no headroom | 4585 | normal | calm, False | [9.49, 8.2, 8.01], 10 | 7892 | 5801, 3666 | 3339 | 4434 | 1, 205 | 2788 ChatGPT |
| g1-m03 | no | draining; no headroom | 4584 | normal | calm, False | [9.93, 11.37, 11.44], 10 | 6994 | 9627, 1614 | 3845 | 4765 | 0, 0 | 2922 gn/T/semio-captured-loaders-501/baeee11cbf8fe0be |
| g1-m06 | no | no headroom | 4822 | normal | calm, False | [7.01, 5.68, 4.94], 10 | 3445 | 4106, 3338 | 3129 | 4358 | 5, 2004 | 2107 ChatGPT |
| g1-m07 | no | draining; no headroom; withholds cargo, run | 3563 | normal | calm, False | [7.86, 8.77, 8.4], 10 | 8036 | 14944, 13493 | 2844 | 3856 | 3, 2198 | 2906 gn/T/semio-captured-loaders-501/fa5764192b231570 |
| g1-m10 | yes | - | 4340 | normal | calm, False | [8.05, 7.38, 8.71], 10 | 7198 | 6346, 4134 | 3645 | 4965 | 1, 213 | 2060 Claude |
| g1-m11 | no | draining (our mark until 15:36: far behind, results unreliable); no headroom | 3160 | warn | danger, True | [7.2, 5.81, 5.09], 10 | 10305 | 10298, 6934 | 2367 | 3500 | 11, 1473 | 3660 gn/T/semio-captured-loaders-501/7a83239a786a2199 |
| g1-m14 | no | draining; no headroom | 6005 | normal | calm, False | [1.97, 2.41, 2.62], 10 | 3166 | 2411, 2327 | 3091 | 4074 | 0, 0 | 620 5cfda11c79/7a83239a786a2199172c2fa3232dcfdab5a10 |
| g1-m15 | no | no headroom | 4277 | normal | calm, False | [5.33, 7.33, 8.4], 10 | 4821 | 9705, 7789 | 3178 | 4372 | 7, 5450 | 3830 \040^M💻dev/🧩️catalog/🤖️generated --catalog-targe |
| g1-m16 | yes | - | 4654 | normal | calm, False | [5.24, 5.71, 5.42], 10 | 6928 | 6476, 2172 | 3689 | 4702 | 6, 759 | 2600 ChatGPT |
| g1-m17 | no | no headroom | 3703 | warn | guard, True | [5.73, 6.78, 6.62], 10 | 8405 | 9229, 6551 | 2458 | 3445 | 6, 3080 | 2292 ChatGPT |
| g1-m18 | no | draining; no headroom | 4088 | normal | calm, False | [18.74, 19.67, 20.07], 10 | 3597 | 4610, 3662 | 3214 | 4103 | 2, 382 | 3283 05/RASTER-PLUGIN-END-TO-END/site/vite-direct.ts  |
| g1-m20 | no | draining; no headroom | 4482 | normal | calm, False | [6.41, 5.69, 5.53], 10 | 9285 | 7502, 5470 | 3611 | 4637 | 4, 2631 | 1696 ChatGPT |
| g1-m21 | no | not connected; withholds cargo, run | 4970 | normal | calm, False | [13.38, 12.4, 11.33], 10 | 6260 | 6817, 4634 | 2570 | 2720 | 3, 1644 | 2524 ChatGPT |
| g1-m22 | no | no headroom | 3411 | warn | guard, True | [5.34, 5.33, 5.07], 10 | 6105 | 9449, 8076 | 2608 | 3734 | 8, 4126 | 3381 \040^M💻dev/🧩️catalog/🤖️generated --catalog-targe |
| g1-server | yes | - | 14139 | normal | calm, False | [28.28, 31.5, 39.61], 10 | 4678 | ? | 2705 | 5168 | 0, 0 | 6994 Claude |


# Norm Energy release optimization

The full lean prototype works end to end on the test checkout. The authored release policy still selects thin LTO for Norm Energy and lean for the four other Norm components. The historical note says Energy had already published when the other four moved to the lean policy. No Energy-specific ABI requirement was identified.

| Published artifact | Raw component bytes | Served main core bytes |
| --- | ---: | ---: |
| Current verified lean prototype | 139,308,718 | 139,221,438 |
| Prior thin-LTO release | 132,388,037 | 92,506,215 |

The raw prototype was 5.23% larger and within the model’s 512 MiB input cap. The served prototype core was 50.50% larger than the prior optimized release core. Those builds differ in source cut and browser optimization mode. They do not establish the size of a new lean release.

The release browser recipe runs Binaryen’s size optimizer at or below 128 MiB of transpiled core and uses metadata stripping above that threshold. The current prototype core is already above that threshold, and the prototype receipt lists zero optimized core files. A separate Materials record showed a 226,991,852-byte core exceeded 9,830 MiB under the size optimizer before the memory governor stopped it. No measured size-preserving release recipe applies to the present Energy core.

Keep the authored release selector for the current cohort. A future alternative should measure the actual release core and optimizer peak under a qualified grant before claiming a delivery or memory improvement. Include the received component digest, guest codec and descriptor comparison, DIN V 18599 route, and the complete cohort’s activation receipts in that verification. The full prototype uses the existing lean development recipe.

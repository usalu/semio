# R379 local Pages release

R379 was staged in [/Users/ueli/Documents/ifc.semio-tech.com](/Users/ueli/Documents/ifc.semio-tech.com). It includes high-DPI tiled textures in WebGL and the exact software path, authored one-sided IFC textures, and certified closed solids in the placed and type views. The user controls commit and push. The December 27 runnable proof-of-concept requirement was satisfied by an earlier release.

The full candidate qualification and three exact corrected slices covered 425 unique files, 427 executions, 758 cases and 28,940 assertions. The integrated browser evidence includes Chromium and WebKit GPU at device scale 2, WebKit exact software textures, authored texture sides and the type-map preview. Native IFC export stayed exact in the targeted browser journeys.

The original publishing call installed the authenticated source and produced an ordinary package, then stopped because the qualification registry included paths changed by the release. A separate exact journal replay reproduced the original qualification registry from the saved preimages and verified the expected installed registry. A fresh ordinary build matched the qualified package. Recovery then staged the ten exact Pages assets.

| Evidence | Receipt or digest |
| --- | --- |
| Candidate qualification | `20270101T055015255Z-21069-yxhrgc` |
| Exact corrected slices | `20270101T063120931Z-54739-vz5wr7` |
| Accepted source and release preflight | `20270101T070059203Z-99252-em7712` |
| Original interrupted source-and-Pages journal | `20270101T070108819Z-3048-3jk7ic` |
| Original registry from authenticated source preimages | `20270101T070224820Z-30195-232ums` |
| Independently reproduced ordinary package | `20270101T070224820Z-30196-v450nx` |
| Held recovery inspection | `20270101T070333882Z-54362-o1kh6n` |
| Local staging and physical browser run | `20270101T070342877Z-56232-lpi6f9` |
| Independent physical asset verification | `20270101T070414403Z-61874-g2dbh0` |
| Installed manifest | `aebe44c0e5b0b3f59db832694eb536ba074be7cb8ff0768bef6c375395549c48` |
| Assets | 10 files, 7,061,416 bytes |

Physical Chromium passed two cases and 14 assertions for indexed textures and certified type-map previews in `20270101T070342877Z-56232-lpi6f9`. R387 subsequently replaced this package in the Pages checkout. [R387 local release](ifc-r387-physical-release.md)

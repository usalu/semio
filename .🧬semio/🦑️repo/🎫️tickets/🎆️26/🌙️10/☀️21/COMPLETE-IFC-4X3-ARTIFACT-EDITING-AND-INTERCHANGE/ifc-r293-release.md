# R293 native IFC4 Celsius inspection and editing

The editor keeps the thermodynamic temperature magnitude and unit authored in IFC4. A property with exclusive ownership and one unprefixed SI `DEGREE_CELSIUS` project unit now displays °C and accepts exact signed STEP decimal edits. Kelvin retains its own proof and K label. Missing, duplicate, mixed and ambiguous units and explicit property units retain their read-only behavior.

The positive fixture is a labeled Celsius augmentation of the authentic energy model. The original fixture has unresolved temperature units and remains read-only. Independent WebIFC 0.0.81 decoded the exact edited native file and confirmed the selected property and Celsius unit. Chromium and stock Firefox verified signed decimals, the German comma, language switching, Undo, Redo and draft replay.

| Evidence | Managed run |
| --- | --- |
| Celsius and Kelvin unit and author history, 13 tests and 95 assertions | `20261230T014355169Z-75344-3agsp6` |
| Exact combined Chromium Celsius, unresolved temperature, thermal, gradient and Pages controls, 8 tests and 59 assertions | `20261230T014602764Z-81882-456qzg` |
| Independent WebIFC for authored Celsius and exact native edited source | `20261230T014145557Z-68781-ksl3mt` |
| Stock Firefox 162.0.1 exact combined German Celsius, locale and Undo/Redo | `20261230T014554496Z-81386-stunwx` |
| Strict TypeScript and independent package agreement | `20261230T014517401Z-79559-er06ry`, `20261230T014532921Z-80284-5s51rq` |

The exact authored edit digest is `717fd0c9f4c25bfa049d0dc41037bfb3e54185be2976fda013a04dc241d1e81f`. The candidate inventory is `cf56b74f0b77fca5c3493d9d41b1ed15b7b131b1c3683f5d7892cc139fd674d0`, nine files and 6,625,157 bytes. The exact guarded transaction covers four paths under `3406fddea6345983ae30dafe1ae8ed9e152f528d61a0e47af802618fb7cf7023`. [Detailed IFC4 Celsius evidence](ifc4-celsius-candidate.md)

## Staged and verified

R293 was staged at 01:53 UTC on December 30. The ordinary source build reproduced the two independently authenticated packages. The separate Pages checkout matched all nine exact assets. The completed 14-slice regression verified 311 cases and 3,056 assertions across 232 files.

| Evidence | Managed run |
| --- | --- |
| Source install, strict owner and ordinary package closure | `20261230T015249932Z-2273-o12dp8`, `20261230T015305985Z-2918-yrui4p`, `20261230T015322867Z-3834-18r33r` |
| Pages stage and separate byte audit | `20261230T015348315Z-5306-oi8teq`, `20261230T015353250Z-5466-ejlslc` |
| Full regression and evidence verification | `20261230T015305978Z-2919-yiyk9x`, `20261230T020203066Z-29354-hc7in2` |

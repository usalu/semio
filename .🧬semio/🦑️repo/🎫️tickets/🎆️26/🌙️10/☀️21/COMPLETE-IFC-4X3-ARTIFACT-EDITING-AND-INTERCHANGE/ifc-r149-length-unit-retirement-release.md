# R149 bounds lookup cleanup during imports

Earlier-edition measurement now releases each lookup through one iterator that resumes across work grants. The worker yields through the existing host continuation scheduler in bounded slices. The resolver preserves the original graph and project identity, work accounting, measurement scale and cancellation boundaries.

A neutral six-grant test uses SQLite to independently track 4,099 releases and completion, including zero grant, yield and cleanup after cancellation. The baseline used 4,096 Map and three Set iterators. The candidate used one Map and two Set iterators with identical work and results. The expected red result was `20261228T180406679Z-56425-nkkgas`, shadow pass `20261228T180607824Z-58360-v9pg99`, and ordinary pass `20261228T180853280Z-60946-6ktwmg`.

Five alternating runs measured median JavaScript lookup retirement only. Both variants used 1,024 entries per call.

| IFC graph entries | R148 | R149 |
| ---: | ---: | ---: |
| 8,192 | 3.00 ms | 0.19 ms |
| 16,384 | 20.52 ms | 0.33 ms |
| 32,768 | 83.50 ms | 0.52 ms |
| 65,536 | 582.76 ms | 1.06 ms |
| 131,072 | 2,471.58 ms | 3.78 ms |

Measurements are machine-specific and cover cleanup, while the actual import exercises parsing, preview and exchange. Independent WebIFC 0.0.81 verified both padded official fixtures, IFC4 with 8,244 records and IFC2X3 with 10,238 records. Chromium opened both with measurement enabled. The IFC2X3 file retained the same two diagnostic notices as the unpadded official source. Both Chromium IFC exports matched their inputs byte for byte (`20261228T180739251Z-59900-h2ookd`, `20261228T180833437Z-60682-222hnb`). This browser run was a workflow check and did not measure comparative end-to-end speed.

The ordinary source passed 113 tests across unit, measurement, and earlier worker files (`20261228T180853280Z-60947-ns19mn`) and strict TypeScript (`20261228T180853280Z-60944-vjaut3`). Two independent shadow builds and one ordinary source build reproduced manifest `4ccab9b70af79f5572b21fa082db913c5c8f3578e55cc751da6f5792147a4026` with eight payloads totaling 6,363,659 bytes. Authenticated candidate `20261228T180704096Z-59362-bop73k`, guarded source install `20261228T180845540Z-60869-w1pt45`, ordinary comparison `20261228T180901893Z-61074-aygjql`, Pages stage `20261228T180905752Z-61119-sr1tua` and independent installed check `20261228T180910400Z-61192-ovpom2`.

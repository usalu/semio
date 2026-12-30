# R159 packaged Worker timing

The exact staged edition-worker SHA-256 `6fa555e8d4651ffaaf084d61bfc7bc51cfc024db11dd925bd5763177752fa38a` ran under Bun Worker on this host. Each case appended unattached native property records to the same pinned fixture. Open requested source-only admission. Every export matched the entire input except its one expected nominal label. Receipt `20261228T202105683Z-23122-wo9l52`.

| Edition | Native records | Open | Inspect | Check editing | Apply | Export |
|---|---:|---:|---:|---:|---:|---:|
| IFC4 | 55 | 93.79 ms | 2.11 ms | 4.74 ms | 3.59 ms | 4.55 ms |
| IFC4 | 16,384 | 221.80 ms | 16.80 ms | 16.60 ms | 12.90 ms | 23.52 ms |
| IFC4 | 65,536 | 449.76 ms | 32.92 ms | 24.27 ms | 24.22 ms | 61.84 ms |
| IFC2X3 | 25 | 77.99 ms | 1.76 ms | 2.10 ms | 0.93 ms | 4.02 ms |
| IFC2X3 | 16,384 | 188.48 ms | 12.91 ms | 9.83 ms | 10.81 ms | 17.28 ms |
| IFC2X3 | 65,536 | 484.25 ms | 30.11 ms | 36.08 ms | 28.68 ms | 53.81 ms |

Each 65,536-record source was 4.65 MB. Both Worker openings posted progress within 102 ms. Eligibility and edit posted their first progress within 2 ms. One pass per case under ongoing managed-build load gives a point measurement. It does not measure rendered-geometry or hardware-wide performance. See [the Worker timing script](ifc-earlier-private-label-worker-perf.ts).

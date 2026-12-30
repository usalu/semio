# R281 signed IFC4 length editing

An exclusively owned IFC4 occurrence length with a uniquely declared project SI length unit can be inspected and edited in its native magnitude. The retained model uses property #1197 `IFCLENGTHMEASURE(3.)`. The English and German editors recorded −2.5 as the exact STEP value `-25.E-1` and preserved the native wrapper and unit reference. Undo, Redo and fresh local draft replay retained the expected bytes. Exact owner tests distinguish signed zero and decimal values that round to the same binary64 number. Explicit property units, shared ownership and ambiguous or unsupported project units are refused.

WebIFC independently verified 1,218 records, all 1,217 other records unchanged, and the same export SHA-256 from Chromium and Firefox: `1f29cf72ebd59473bec5062f7653f20393adba175f17b1b152416c77d9eb1b18`.

| Evidence | Managed run |
| --- | --- |
| Strict ordinary TypeScript | `20261230T000941641Z-78931-nwzagt` |
| Ordinary owner, unit and neutral Decimal.js tests, 9 tests and 68 assertions | `20261230T000941664Z-78934-vk2wp3` |
| Exact Chromium length and ratio, 6 tests and 47 assertions | `20261230T000530659Z-69251-enil52` |
| Exact Chromium Count, 8 tests and 47 assertions | `20261230T000837921Z-76980-0idjqe` |
| Stock Firefox 162.0.1 German signed length and exact edit, Undo and Redo | `20261230T000458267Z-68276-6q94hw` |
| Independent WebIFC | `20261230T000825318Z-76430-s7lhqd` |
| Ordinary build matches both virtual builds | `20261230T000950689Z-79219-kiblom` |
| Pages stage and independent comparison | `20261230T000954876Z-79293-n7vaq9`, `20261230T000959226Z-79391-tuf4u4` |

The initial mixed command ran the two compiled browser cases successfully, but tried to resolve new ordinary source files before the guarded update was installed. Its resulting setup errors were resolved by rerunning the source-level tests with the virtual overlay and independently against the installed ordinary source.

A local no-cache Chromium 156.0.8078.4 sample benchmark, five trials per setting at 1280 × 900, measured a median of 154 ms from selecting the language through the first visibly drawn sample frame at normal speed and 307 ms with Chromium's 4× CPU throttling. This is a local built-in sample, with no network or general large-model claim. Receipt `20261230T000941629Z-78933-kccq8y`.

R281 is staged locally for the user's commit and push. Its inventory is `3dce7012c69af4f08ec87bb675f66c909a44b7bcb7a74af9b70006e07330948e`, eight files and 6,657,443 bytes. See also the [full R280 suite](ifc-r280-release.md) and the [R281 concurrent local draft evidence](ifc-draft-concurrent-tabs-evidence.md).

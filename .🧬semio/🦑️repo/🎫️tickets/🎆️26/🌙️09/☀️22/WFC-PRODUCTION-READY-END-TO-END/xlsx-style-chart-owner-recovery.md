# XLSX style and chart owner recovery

The production source evaluator now resolves both `semio-s-artifact-stdio-xlsx-base-number-format` and `semio-s-artifact-stdio-xlsx-base` under normalized WASI p2 and Darwin cfg: 72 records, zero failures (`20261227T061856170Z-34781-gbvwgh`). This is source closure, not Rust compilation or behavioral validation. The test-cfg pass remains blocked by a malformed current `include_str!` in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs:366`: its filename contains an entire `assert_eq!` statement before `goto.json`. The same corruption is on all five surveyed peers and the added test is absent from Git HEAD; no matching local XLSX `goto.json` was found. No guessed fixture or test edit was made. Receipt `20261227T061856231Z-34780-jja9cf`.

Recovered repository-relative files:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/🎨️inherited-style/🦀️.rs` — SHA-256 `4609355cd7f2f504b45e1af39cfa1369b6a50d7669be4c075eaa37929634d53f`; g1-m11 and g1-m16 had the exact live caller, m16 lacked the target.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/cartesian-geometry.rs` — `ccc098c997922e51f6fde307343324d8c2dfd08365fee0c6fa7182ef56f18e7c`; g1-m11 target, and its chart caller differed at that moment by exactly `match local.as_str()` versus `match local`. The declaration and all geometry calls were unchanged; g1-m16 matched live and lacked the target. Receipt `20261227T061438248Z-6320-4czcgj`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/pie-geometry.rs` — `ec7ce4219d7c2662f52ad8072d5e5fa0a7673d4fde866e3c8da85a69d6a56449`; g1-m11 target, g1-m16 matched the current caller and lacked the file. The g1-m11 caller had evolved independently: scope bounding and scatter admission differ. We checked the entire SVG rendering function byte-identical and matched pie declarations, geometry call sites and numeric bounds before retaining the exact leaf, without replacing the live caller. Receipt `20261227T061822379Z-30430-aql11l`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🖌️fill/🧪️tests/🧫️resume.json` — `4c525d2f8984929b0ff14262facd4cd31a13df0a1e1b64b9fa53d344785e1732`; g1-m11 and g1-m16 matched the test caller, m16 lacked the file.

Peer caller and target bytes were rechecked at installation, with exclusive creation. No compiler was started.

## Test closure repair

The previously blocked test closure is now resolved. The malformed include reference in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs` was repaired to the adjacent, newly authored `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🔬️unit/🧫️goto.json`. Four neutral cases cover empty, used-dominant, target-expanded and Excel maximum extents; SQLite 3.50.4 independently produced the expected values (`20261227T062134760Z-53542-6nsdjq`). The original fixture was unavailable on surveyed peers and absent from the older Git test.

The next missing viewer chart fixtures were recovered from g1-m11, whose caller differs from live only by one additional unrelated scatter-admission test row; g1-m16 matched live and lacked the fixtures. All referenced fixture-facing test code was unchanged. Receipt `20261227T062305219Z-62431-98zztl`:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/line-chart.json` — `fe6c11a949fae881d4a941e0357b593fff96c9db68d381b073279bb934f68120`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/pie-chart.json` — `33407c4ba9a380cdda1092a727b372f0356f86a7e3af149d91126081acb60b75`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/pie-chart.xlsx` — `e650fd8365a13c25fd397367c6ce2dd846c7c4b5652896b0fab707cf689375d0`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/doughnut-chart.json` — `4ff32863dbbd3ae2400d0ff5a261fac4f72a4eae60579ced97ac9c3171a24c17`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/doughnut-chart.xlsx` — `dff9e1b3f22fe5ef10bf65cc1cd35551db7673252d3e8685bb979a7b96d1753f`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/area-chart.json` — `5fe0b876d02ff5222d5a76de471d51fb8daf5f3f433e41eedda4c9d9c1e52f77`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/area-chart.xlsx` — `b5203fb43fc7ed9c5ca4006af7bfe655aed006ed77f0269da0f246e713885db1`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/scatter-chart.json` — `7d3c2e2d9eebcc717c53c97095dec22879a0dac681cb9073a8be51f71c7b646e`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures/scatter-chart.xlsx` — `e46db138d889cfc2d4455361b9c2c1d3ad6166fc88e790ff1347c65ce2042a5d`

Normalized WASI p2 and Darwin cfg(test) closure now passes 150 records with zero failures (`20261227T062334128Z-65422-et1ggs`). The fixture validation and source-closure pass do not compile or run Rust tests.

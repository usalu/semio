# IFC editor R236 release evidence

R236 was staged and independently byte-verified in the local Pages checkout. The eight payloads total 6,551,738 bytes with inventory `8e9f883eecc31af7c566c3dbac3d9df2698e59f8c79dfd2d42d3bcd0ee387dff`. R237 later superseded it. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

The inspector reads exact positive-length values in admitted IFC2x3 single-value properties. It displays the original Wellness Center model's Roughness on #246 through #344, #318 and #317 as 914.4 mm. The panel discloses an explicitly assigned or uniquely resolved project SI length unit with a compatible dimension. It leaves unsupported units unresolved and refuses malformed, zero, negative and complex positive-length values. Apply remains unavailable for this property in R236. A separate exact retained edit is under development.

| Verification | Runs |
| --- | --- |
| Independent WebIFC source and declared property witness | `20261229T193251180Z-19627-qxngn8` |
| Exact Chromium, 5 tests and 82 assertions | `20261229T195249927Z-54283-rib8xs` |
| Ordinary edition owner and property tests, 13 tests and 43 assertions | `20261229T195325631Z-55390-old8h7` |
| Guarded install, ordinary build and ordinary strict TypeScript | `20261229T195315399Z-55093-jyem9l`, `20261229T195325632Z-55388-kjaebw`, `20261229T195325631Z-55389-mtxb6v` |
| Independent package builds and ordinary byte match | `20261229T195243018Z-54097-a1bn5u`, `20261229T195332448Z-55623-hg27i6` |
| Stage, independently verified checkout | `20261229T195339684Z-55832-qugmek`, `20261229T195601439Z-60477-xvoe20` |
| Stock Firefox 162.0.1 in English and German, byte-exact native IFC download | `20261229T195635148Z-62221-mriz1j` |

See [property scope and oracle](ifc2x3-positive-measure-report.md) and [production gates](ifc-production-gates.md).

At 20:06 UTC, the ordinary earlier-property query was observed at its exact pre-R236 digest while the edition owner and panel still matched R236. The mixed graph failed TypeScript in `20261229T200610090Z-80570-ksuug4`. The precise guarded repair reproduced the original authorized query postimage in `20261229T200756369Z-83412-qaqegz`. Its sibling files remained byte-identical. An ordinary rebuild again matched all eight authenticated R237 assets in `20261229T200817126Z-83878-s2frh6`. The independent cause of the one-file revert was not observed.

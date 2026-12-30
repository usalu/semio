# Mounted scenario scope

The full authored Hub index now includes additional Norm tags. Browser mounted recipes and `mountedAuthoredOwnerIdsV1()` continue to select the full authored catalogue and its dependency closure. The protected native driver, evidence parser and fixture intentionally exercise the five tags listed in the native contract; their exact membership is checked against the corresponding authored index entries. No runtime tag restriction or catalogue tag removal was introduced.

`native-mounted-group-gate.test.ts` uses SQLite to project the authored index by the native contract tag list, comparing every member. It also checks that a new unrelated tag does not change those scenarios and that removing an authored member fails equality. `hub-mounted-full-selection.ts` compares the entire selected owner union to an independent SQLite JSON query, while requiring the former 26 owners as a subset and preserving the dependency-closure oracle.

The nine-file focused suite passed 71 tests and 257 assertions in `20261229T160302157Z-26025-lss1z0`. The direct `repo ./.../hub-mounted-full-selection.ts --language=en` proof passed. These checks do not claim a mounted browser or native execution.

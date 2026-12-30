# R276 standalone IFC editor release

R276 was staged and independently verified in the Pages checkout. The eight-file inventory totals 6,646,665 bytes with SHA-256 `a4c5a449a2bda9b698de9780b1e962b7b021849d2ef8969bfdf3e222350c066a`.

Isolate frames a selected visible authored IFC4.3 grid while temporarily hiding bodies. Exit restores the previous camera, hidden body, section settings and selected grid. The isolated view survives turning reference axes off and on. R275 reproduced the disabled action (`20261229T233634726Z-30957-9yrdeb`). Exact R276 passed 8 tests and 79 assertions across grid isolation, visibility, editing, sections, keyboard and camera interactions (`20261229T234249068Z-40192-0pyxkp`). The independent Three.js comparison and neutral schema validated the isolated bounds. The native IFC export remained byte-exact. [Grid isolation evidence](ifc-grid-isolation-release.md)

Strict candidate and ordinary validation passed (`20261229T234205447Z-39352-1oj6y9`, `20261229T234336662Z-41277-ztq050`). Two independent bundles authenticated (`20261229T234233085Z-39856-q44eae`); source plan `e1eaf60fbe5163bc21edfa3fe0c06a5b80a53c9a42602aeba5972f7e779755c5` applied successfully (`20261229T234318598Z-40877-1nsw3f`). Ordinary package and checkout comparisons passed (`20261229T234344719Z-41506-smw22s`, `20261229T234350950Z-41609-cfayhn`, `20261229T234355061Z-41723-agj5ur`).

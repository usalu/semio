# Teaching dependency binding investigation

The portable capture failed because `🎓️teaching/node_modules` points to missing generation `.cache/b/d/m/j/e80bd393efa631b033d5`. Its link birth, modification, and change timestamps are 2026-12-19 17:43:24 UTC, predating the latest root dependency ensure. This does not support a conclusion that ensure repointed it.

A bounded lstat-based source walk examined 321 managed `node_modules` symlinks, including dangling links. Seven lacked their generation receipt, all in teaching and all targeting this same missing generation. The earlier exists-based scan found 314 links; the seven dangling links explain the difference. The walk excluded hidden and generated directories, so it is not a global cache integrity proof.

The supported targeted repair `SEMIO_FLEET_FETCH=off repo dependencies sync --scope '🎓️teaching'`, run `20261220T025531194Z-30145-btdmtl`, completed successfully. A repeat bounded lstat audit examined 321 links with zero missing generation receipts; all seven teaching targets and their receipt now exist. No links or receipts were manually changed. This validates local presence, not a complete portable capture or proof against subsequent cleanup.

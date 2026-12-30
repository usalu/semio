# R51 and R52 import closure recovery

R51 stopped during graph discovery on the captured clipboard activation import of an absent table-paste owner. [The table-paste recovery](table-paste-owner-0852.md) records exact authored source, schema, and test files recovered from g1-m11. All 14 current clipboard/table tests pass (`20261228T085213087Z-55421-e6v3nv`).

The broader workspace scan also found a missing Board2d fixture and three IFC prototype imports. The Board fixture came from g1-m21, SHA-256 `bcbf971d9a9e654ced266e57376c1d5da92fad541a257e0149639643960ed617`. [The IFC prototype recovery](IMPORT-RECOVERY.md) records the three authored g1-m18 modules and the exact matching importer. All ten imported runtime exports resolved in a focused Bun execution.

The first live link after those repairs caught a separate missing viewport window utility. Ink and Board both import it. R52 (`20261228T085148312Z-54347-iaak20`) had already captured `cf5dc716c712ec0f45561fab3e2bc8abcb439314307e92e83425c2913ea03edd` with that file absent. I cancelled the owned R52 run while it was waiting for its graph grant. The missing viewport utility was recovered exactly from g1-m21, SHA-256 `aec4fe0d94315cf1a4bbc9292374c6520a60ef780d76bc4493021a73c0bd2d3c`.

The live BIM React link then passed with 2,432 modules and zero unresolved imports (`20261228T085312314Z-57681-vq3ldl`). The focused Board browser-DOM suite passed 27 tests (`20261228T085312314Z-57682-npk4a8`). jsdom logged its expected pixel-context limitation in that suite, whose assertions concern gestures, local utility and DOM input. No packed release candidate has been produced.

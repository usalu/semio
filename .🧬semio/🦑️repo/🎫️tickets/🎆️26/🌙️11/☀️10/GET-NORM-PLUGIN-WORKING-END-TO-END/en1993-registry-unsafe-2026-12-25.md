# 🔧️ EN 1993: four values of the shared table on the unsafe side (25 December 2026)

Patch: `registry-en1993.patch` (`patch -p1`, dry run clean against live on 25 December). The EN 1993 code already limits all four itself, so no result depends on the patch; it corrects the rows shown to the user. No pinned count changes.

| Row | Before | After | Source |
|---|---|---|---|
| `1-3.fastener.screw.bearing-thick` | 3.2 | 2.1 | print: DIN EN 1993-1-3:2010-12, Table 8.2, page 73, Nds. MBl. 37h/2012 page 293 |
| `1-3.fastener.rivet.bearing-thick` | 3.6 | 2.1 | print: the same, Table 8.1, page 72, page 292 |
| `1-3.fastener.screw.pull-over` | 1.5 | 1.0 (half of it under wind) | print: the same, Table 8.2 |
| `1-8.3.12.ic.mu` | 10 1/mm | 0.394 1/mm (10 per inch) | recalled (Crawford and Kulak 1971), stricter |

A second independent reading of the three printed values is outstanding.

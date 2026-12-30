# Forms selection placement performance

Question insertion used a full document lookup for each selected ID before choosing a location. Page insertion also repeated document scans. The TypeScript implementation now ranks the selected IDs once for question placement and searches backward from the last page for page placement. The Rust implementation uses the same lookup order and stops as soon as the highest-priority live question is found.

On the neutral 40-page, 1,600-question vector, both insertion locations match Lodash. The original implementation read question IDs 2,561,600 times in the paired lookups (20261228T143220426Z-60464-vtz5g4). The new implementation performed 41 reads (20261228T143403446Z-64476-jgb0eb), with unchanged locations. This measures the TypeScript planner. Browser latency remains to be verified.

The latest targeted suites passed 27 tests and 2,080 assertions (20261228T143403446Z-64477-m6gcgy). The 20-file Forms suite passed 163 tests and 12,610 assertions (20261228T143310105Z-62294-bofg5c). The native test consumes the same fixture and awaits the compiler.

A seeded fast-check run compared both TypeScript placement functions with independent Lodash lookups across 1,000 TypeScript selections with stale IDs, arbitrary selection order, empty pages and explicit page targets (20261228T144224345Z-84415-d1pi4b).

Cut and Delete now also collect each selected question's owning page in one pass. The 1,600-question test fell from 1,280,800 ID reads (20261228T144516145Z-91098-xdhojf) to 1,600, with all deletion events matching Lodash. The 21-file Forms run passed 164 tests and 12,628 assertions (20261228T144606696Z-92987-0w1nv6). The native source and test passed grammar checks. Native program execution remains pending.

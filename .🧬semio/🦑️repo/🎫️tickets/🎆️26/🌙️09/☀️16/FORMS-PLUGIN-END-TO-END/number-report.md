# Numeric response reports

Finite numbers could overflow their sum, median, histogram range or rounded labels. A large scale minimum also overflowed Rust integer addition. Shared regression cases cover large positive values, a mixed-sign range, and subnormals. Both implementations now use overflow-safe fallback arithmetic and histogram endpoints; Rust scale limits saturate.

TypeScript report suite: 7 passed, including the shared regression and existing d3-array comparisons. Rust regression was added but native execution remains unverified because the coordinator reported the native build blocked and requested no heavy build.

Histogram labels now retain precision when rounding would merge neighboring values or boundaries, and use compact scientific notation for extreme magnitudes. Shared fixtures assert distinct small values, compact large values, and unique subnormal intervals. Focused TypeScript suite: 7 passed, 63 assertions. Rust execution remains unverified.

## Results chronology

Table imports retain supplied timestamps and append responses, so stored order may differ from chronology. Results now shares timestamp order across Table, Single and click-through; timestamp ties retain insertion order in either direction. A bounded revision-keyed cache retains the chronological proof, and large unordered sets reuse the revision-stamped report positions. Rust report sorting compares u64 timestamps exactly. The shared fixture covers unsorted timestamps, ties and integer timestamps beyond 2^53. TypeScript report tests and the d3-array ordering oracle passed (8 tests, 67 assertions). Rust UI/order tests were added but not executed due to the native build constraint.

## Exact numeric answer ordering

Report scalar formatting now prints signed and unsigned integers directly, preserving values beyond 2^53. Numeric sort retains the original number variant and compares mixed integer and float values without narrowing integers, including out-of-range floats and stable ties. Calculated-number formatting and histogram aggregation remain unchanged. The shared typed-string fixture covers adjacent large integers, signed and unsigned bounds, fractional values, mixed equal values and large floats. The TypeScript fixture oracle uses d3-array ordering with JavaScript BigInt and Number comparisons: 9 tests passed, 69 assertions. Rust report tests were added but not executed due to the native build constraint.

## Exact quiz scoring

Scoring previously widened all numeric values to binary64, accepting adjacent integers above 2^53 as equal. Shared schema value comparison now handles exact signed, unsigned and floating values and is reused for sorting and scoring; NaN remains unequal and equal infinities retain prior behavior. Correct-answer display and parsing also retain integer precision through the shared numeric text helper. Shared fixtures cover mixed forms, limits, nested values, score results and authoring round trips. Focused TypeScript report and scoring suites passed: 12 tests, 103 assertions, including a d3-array mixed-number oracle. Native Rust tests were not run because the native build remains blocked.

## Exact wide integer charts

Report tallies retain exact numeric variants for sorting and discrete bars. Wide integral ranges use integer arithmetic for eight equal-width bins and exact fractional boundary labels; Results reads JSON-safe exact endpoint text. The shared fixture covers adjacent values, repeated counts, signed/unsigned limits, negative fractional boundaries and mixed integral floats. The TypeScript twin accepts BigInt in memory, emits JSON-safe summaries and checks counts against lodash; JSON numeric transport itself still cannot carry BigInt without an exact-value decoder. For more than eight distinct values containing non-integral floats, the existing continuous binary64 histogram remains in use, so its boundaries and counts retain binary64 approximation; averages and medians also remain binary64. Focused TypeScript report suite: 10 passed, 89 assertions (receipt 20261226T164216528Z-11218-nhbwx4). Repository strict TypeScript closure passed (receipt 20261226T164147921Z-8585-0sor70); the combined source suite passed 168 tests. Rust fixture, report serialization and Results UI tests were added but remain unrun due to the native build constraint.

## Linear quiz answer lookup

Score and per-question results now index answers by question ID once in both Rust and TypeScript, retaining the first answer for duplicate IDs and continuing to ignore unkeyed questions. The shared fixture covers wrong-first, correct-first, empty-first, unmatched and unkeyed answers. A 1,024-question reversed-answer case recorded 524,800 ID reads before the change and exactly 1,024 per scoring operation after it, with lodash grouping and d3-array totals as independent oracles. Focused TypeScript suite: 7 passed, 57 assertions (receipt 20261226T172444690Z-79804-v4gt6i). Strict targeted TypeScript check passed (receipt 20261226T172501589Z-81688-9t73zz). Rust fixture test added but not run due to the native build constraint.

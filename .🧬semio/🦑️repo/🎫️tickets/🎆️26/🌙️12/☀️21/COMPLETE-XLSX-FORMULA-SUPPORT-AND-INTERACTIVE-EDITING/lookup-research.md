# Lookup and reference calculation

The scalar calculation call receives the home sheet but not the formula cell coordinates. Zero-argument ROW and COLUMN therefore require propagating the formula origin through scalar evaluation. Area iteration is sparse and skips blank cells; lookup and index functions need coordinate-based access to retain positions. The unchanged-expression check must recognize supported lookup names and recursively check every argument, including return ranges, to invalidate caches conservatively. Unsupported array-returning cases must remain unresolved until the evaluator can represent arrays.

No lookup implementation was committed by this lane.

Exact MATCH, VLOOKUP and HLOOKUP implemented for explicit exact mode and up to 100,000 positions. Python formulas 1.3.4 independently returned expected results for four representative expressions in lookup-oracle.py. Rustfmt parsed the module; --check reported formatting differences.

Approximate MATCH/VLOOKUP/HLOOKUP, scalar INDEX, and linear XMATCH/XLOOKUP were added. Independent formulas 1.3.4 oracle passed 13 expressions (lookup-oracle.py). Rustfmt parsed the module, but reported formatting differences. Native test-rust remained pending. Binary search modes, array results and ranges above 100,000 positions remain unsupported.

Implemented ROW, COLUMN, ROWS, COLUMNS, AREAS, ADDRESS, with formula origin stack for zero-argument ROW/COLUMN. Added sparse positional iteration and binary search modes for XMATCH/XLOOKUP. The independent formulas 1.3.4 oracle passed 22 expressions, including binary searches and ADDRESS. Union references, dynamic array results, and lookup axes overlapping array groups remain unsupported. Native build was delegated to the coordinator.

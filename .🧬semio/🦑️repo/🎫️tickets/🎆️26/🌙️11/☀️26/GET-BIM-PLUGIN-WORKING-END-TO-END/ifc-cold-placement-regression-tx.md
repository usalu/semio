# IFC Cold Placement Regression Candidate

Candidate tx adds a focused executable Rust test to the existing wall unit suite. It emits two distinct wall products with distinct placements using the IFC writer, verifies the exact placement of each, and rejects non-wall, malformed, zero, and missing product IDs. It also checks that the first wall does not resolve to the second placement.

The issued opening boundary itself is not directly exercised: reaching it requires an issued snapshot, paid wall shapes and levels, and a writer advanced through all prior stages. The existing mounted end-to-end fixture exercises the normal path but has no seam to inject an arbitrary placement into that call.

The official stage reader and input checks passed for all 43 files (digest 56a344feb9c4f9ac62fe4f7b7bb2b51d8f31f9cad428f381b1a38806a477f747, run 20261212T035723431Z-47632-g8xi83). Rustfmt parsed the test postimage (run 20261212T035723442Z-47631-oja2lz). Patch SHA-256 139d66d156d8bbba30e60dac92e605669dc9744562e37b7e743e395301331b67. The test has not been compiled or run.

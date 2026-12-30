# Bounded adjacency previews

Long Space names or long conflict messages previously exceeded the matrix label capacity and refused the whole view. Pair labels now share the available UTF-8 byte budget across both names while reserving the separator and kind. Headers, row labels and conflict previews use the existing bounded text representation. Conflict generation uses the active view's locale. Authored names and adjacency action IDs remain exact.

The neutral fixture includes four ordinary and overlong cases, with non-ASCII text on both sides. Ajv and a UTF-8 decoder independently verified the fixture with nine assertions under `20261226T230541487Z-32081-bhpmi3`. All four cases also passed with the exact production Rust formatter under `20261226T230541428Z-32082-q02du8`. Rust parsed the matrix and Checks sources under `20261226T230713111Z-37626-cxoqnl`. The real projection test for a German matrix with two long names and a duplicate pair still needs to run natively.

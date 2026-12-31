# Acoustic analysis report contract

The CSV projection has 17 canonical columns and seven rows per source/listener pair, bounded at 448 rows. Broadband rows leave room decay and air absorption cells empty; unavailable numeric metrics are empty cells interpreted as null. Source and listener identifiers use the browser's formula-prefix escape.

The shared CSV fixture uses the existing native pair metrics scene with special-character identifiers and four pairs. The browser simulation is checked against every fixture cell with d3-dsv and Ajv independently validating CSV and schema. Numeric comparisons allow floating-point differences between implementations.

The focused test passed using `repo tools exec --light node -- --test` on `analysis-report.test.mjs`. The repository test-file runner was also requested but waited for machine capacity.

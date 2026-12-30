# XLSX cell-style and sheet-pane recovery

Authenticated `g1-m22` supplied the cell-style and sheet-pane files below in `20261227T102235577Z-53273-cym7pp`. Each byte length and SHA-256 was checked against its read receipt. Its declaring `cell-address/🦀️.rs` hashes to `ce68ae96fb719af120053684afa6fbbd75aadfce5108415db55cd80bb353768f`, exactly the live parent. The following absent files were restored from those exact bytes using no-overwrite hard links in `20261227T102550641Z-62017-hvrr3k`:

- `🎨️cell-style/🦀️.rs`: `3f7b8996770cf319f610c9f7b5a17287fe51ddafd4a68c7f99b681cc8f812545`.
- `🪟️sheet-pane/🦀️.rs`: `179e311b3ef39aca7457c250ba19e757d27f74eddb0086ad8b3d0491da164aad`.
- `🪟️sheet-pane/frozen-grid.rs`: `214602fb1276e5f9e72603c2beb26f46794f2d63693f35288116dd1afcea2037`.
- `🪟️sheet-pane/frozen-grid-test.rs`: `c13e2d762accb4acf5645dc7fb66fbcb542d2f2c351706e2a426ce1246ab38c1`.

The pane root's local source includes are the two frozen-grid files; the test's only further local include is `frozen-grid-fixture.tsv`. Cell-style and frozen-grid have no further local source includes. All ten authenticated peers reported that TSV missing. It was independently authored, not presented as recovered peer bytes: seven tab-separated cases supply exactly the test's name/state/x/y/rows/columns/XML fields, including no axes, one frozen row and column (the live renderer's existing table-picks case), each axis separately, frozenSplit, an ordinary split and Excel maxima. Its SHA-256 is `2e5b9ef268be59d433caf2197450a89b09c91681d90b85033a39c548ec4f42f6`.

The new `frozen-grid-oracle.test.ts` independently parses each XML worksheet with JSDOM, checks every pane attribute and computes the expected axis counts. It passed 1 test / 43 assertions in `20261227T102524762Z-60917-jkchc4`. The current renderer's existing frozen-axis test is hard-coded and does not read this fixture; no renderer behavior test was changed or run. The restored Rust source and native test were not compiled or run under the current capacity constraint. Parent/hash compatibility and the oracle do not by themselves prove native behavior or the full release graph. No chart, cell-text, inherited-style or notation file was changed in this batch.

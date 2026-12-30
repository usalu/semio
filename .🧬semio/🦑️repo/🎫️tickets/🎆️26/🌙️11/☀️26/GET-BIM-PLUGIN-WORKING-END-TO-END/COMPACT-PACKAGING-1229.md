# Compact Pages packaging, 29 December

The finisher writes a fresh compact candidate: `manifest.json` and digest-named files in `objects/`. No nested logical site path is created under the ticket. Logical URLs and bytes remain in the manifest; the native sealer and promotion installer consume this candidate. Retained old immutable cohorts are authorized by two independent pinned catalogues, not copied into the candidate.

The historical raw corpus was inspected read-only with `site/packaging-corpus-test.mjs`, receipt `20261229T133944021Z-89339-vw0cy6`. The output was `{"rawFiles":1695,"plannedPaths":3384,"rawMax":160,"logicalMax":267,"logicalOverLimit":14,"objectMax":194,"pagesMax":186,"journalMax":201}`. Path units include decomposed Unicode. Compact objects and actual Pages staging fit the measured local roots; materializing logical paths in the ticket does not. This does not establish that a future raw build or another machine fits. The finisher checks raw source and proposed plus actual destination and journal paths when `SEMIO_PAGES_CHECKOUT` is set. Its input root itself must fit.

All raw assets are retained, including dynamically resolved GLBs. For the historical corpus, previously excluded assets total 125,203,855 bytes, including a 679,032-byte pattern GLB. Total projected output is approximately 272 MB before new build changes. No real pack was run during concurrent compilation.

The normalizer handles a small independently generated Vite fixture: absolute asset URLs and Vite preload entries are renamed to the immutable bundle tree while relative chunk imports remain relative. Known unsupported references fail closed. The actual managed BIM build has not yet been checked and might expose additional forms. The finisher currently buffers input assets and release maps in memory, despite incremental progress and cancellation; it is not an end-to-end streaming packer.

## Invocation once matching build artifacts exist

Run from the repository root, replacing both bracketed source arguments with verified actual paths and choosing a fresh direct ticket-generated child:

```sh
SEMIO_LANGUAGE=en SEMIO_PAGES_CHECKOUT='/Users/ueli/Documents/bim.semio-tech.com' repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/site/finish-1228.mjs' '<verified source snapshot>' '<verified managed raw Vite output>' './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/p' --previous '/Users/ueli/.sbct/pubtest/release.json' 0d7e647a77972d54d976d285cfad7628b1654596ff1c2e7c67d27a96bcb2ef79 --previous '/Users/ueli/Documents/bim.semio-tech.com/release.json' 4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a
SEMIO_LANGUAGE=en repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/pages-install.ts' --seal './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/p' '<matching component SHA-256>'
```

The finisher prints progress, first-visit size and compact manifest SHA-256; the separate native seal prints its JSON receipt. Preserve both pins and acceptance evidence. The seal is not browser acceptance or a compiler provenance proof. This invocation has not been run with real new artifacts.

## Evidence integrity and checks

The four plugin evidence filenames `🧾️receipt.json`, `🧾️sources.json`, `🧾️transpile.json`, and `🔣️.json` retain exact input bytes. Local home or source-root strings, including JSON-escaped variants, cause rejection instead of normalization. This is a local-path check, not a proof against every possible foreign host path.

Managed static mode enables `gzipSiteCoresV1`. Its already compressed `.core.wasm.gz.bin` names do not match the finisher raw-core regular expression and are copied byte-for-byte; the fixture verifies that boundary. The combined finisher, actual native sealer, Vite layout and release suite passed 12 tests and 167 assertions, receipt `20261229T134758499Z-7438-murplm`. The negative evidence-path regression failed before the fix, receipt `20261229T134659436Z-5094-306q4w`. Compact helper tests separately passed 12 tests and 58 assertions, receipt `20261229T133735567Z-84374-rknq91`.

The exact new candidate, real historical-to-new browser upgrade, accepted receipt and final transactional installation remain outstanding. No browser or actual Pages checkout write was performed for this work.

# Public AC1018 block-preview candidate research

No independently confirmed nonempty **BLOCK_HEADER** preview or clearly file-specific fixture license was established in this read-only pass. Do not equate a drawing thumbnail with a block-header preview.

LibreDWG's official mirror has these public candidates:

- [test/test-data/2004/Constraints.dwg](https://github.com/LibreDWG/libredwg/blob/master/test/test-data/2004/Constraints.dwg), GitHub reports 62.3 KB.
- [test/test-data/2004/Surface.dwg](https://github.com/LibreDWG/libredwg/blob/master/test/test-data/2004/Surface.dwg), GitHub reports 159 KB.
- [test/test-data/example_2004.dwg](https://github.com/LibreDWG/libredwg/blob/master/test/test-data/example_2004.dwg), GitHub reports 183 KB. LibreDWG's [issue 539](https://github.com/LibreDWG/libredwg/issues/539) describes a nonempty drawing-level BMP preview in this example; that is not evidence of a block-header preview.

The 2004 directory and names are candidate version indications, not a byte-level AC1018 check. An individual, bounded reader pass would need to verify the six-byte signature, enumerate BLOCK_HEADER records, and independently report a nonzero preview length and exact bytes while respecting object boundaries. Upstream [README](https://github.com/LibreDWG/libredwg/blob/master/README) states GPL-3.0-or-later for the program/library and the repository has [COPYING](https://github.com/LibreDWG/libredwg/blob/master/COPYING); neither inspected page specifically establishes authorship or per-file redistribution permission for these binary test drawings. Confirm fixture-specific rights and compatibility before incorporating any into this repository. The public file pages expose rounded sizes only; exact bytes and stable commit identity remain unverified.

No candidate was downloaded, no native build started, and no content claim beyond the cited source is made.

The GitHub file history identifies the commit that added this coverage drawing and its sibling conversions. The commit does not state its drawing-specific license. [Pinned LibreDWG coverage commit](https://github.com/LibreDWG/libredwg/commit/ebbefbf870006db9d4bc116276ab5466170bc74d)

The pinned `example_2004.dwg` bytes matched the observed input extent and SHA-256 in `20261228T050052566Z-56557-z3uylt`. The current `ac1018-preview-public-probe.mjs` enforces that exact revision, extent and digest. In `20261228T050147115Z-58884-4xteuc` it confirmed the AC1018 signature, 16 block headers and both positive preview digests using LibreDWG. LibreDWG returned its previous read status code 4. The runner retains no binary or preview bytes and uses the installed test reader only. This is an independent positive case for an isolated Semio reader comparison. It is not a vendored fixture or an AC1018 browser proof.

## Bounded in-memory reader probe

Run 20261228T050010798Z-54687-sxyly1 used the installed @mlightcad/libredwg-web 0.10.1 and the reusable ac1018-preview-public-probe.mjs. Each response was limited to 250,000 bytes, redirected responses were rejected and the bytes were held only in memory (including the WASM virtual filesystem); no DWG or preview payload was saved. All three six-byte signatures are AC1018.

| Candidate | Bytes | File SHA-256 | Reader status | BLOCK_HEADER getter results |
| --- | ---: | --- | ---: | --- |
| 2004/Constraints.dwg | 63,816 | df59bb7d1aa251240f45c3eb6b3e945abd651cfd47ce71aa12eec6cc0b4e78cb | 64 | 3 entries; all null |
| 2004/Surface.dwg | 162,991 | 7ba7ea2e6e89a01094d4ffe104dd1cfc03513d1991bd223aeac1a3186a6c38d3 | 4 | 3 entries; all null |
| example_2004.dwg | 187,890 | e72d5e86d5d36d64b08822fb25a46079f592fd895a6157b1b8d9b07775e06108 | 4 | 16 entries; indexes 3 and 4 each 2,088 bytes; remaining 14 null |

The two nonempty getter-returned byte arrays have respective SHA-256 3e09a478876dd0da3df40ce58c95774abb245c252c7378671aea8c43b0e88b27 and c0a5093fbe869177b1a645f3ab32dc3c0ff919293a17d026a9cceb38f3f0de04. These are block-header getter results, not the file-level thumbnail. The library emitted nonzero error codes while still returning objects: its exposed enum maps 4 to UNHANDLEDCLASS and 64 to VALUEOUTOFBOUNDS. Thus counts and null results are observations of a partial read, not proof that no other preview exists; neither result verifies image semantics or a physical frame bound independently. Indexes are this reader's enumeration order, not durable identifiers. The source URL uses master; the file hash identifies the bytes seen in this probe.

This positive technical observation justifies a separate file-specific licensing/authorship investigation before copying a candidate or its preview bytes into a checked-in fixture. The probe did not establish redistribution permission. The existing native preview warning and writing refusal remain appropriate.

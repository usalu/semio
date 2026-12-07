# Broad Search Parent Identity Projection

The earlier admitted native search spent 16.15 seconds acquiring paths in a 24.01-second run. An acquisition sample that caught the serial record consumer showed `listed_folder` spending 130 of 486 main-thread observations building folder IDs. Those stacks included building the parent chain and deriving the kind and name of each ancestor. The worker traversal already acquired independent directories concurrently. [Completed profile](🗑️generated/routes/parallel-search-profile-full.json) · [Consumer stack sample](🗑️generated/routes/parallel-search-sample-11.txt)

When a deep folder or file needs an ID, the native Codebase now extends an exact direct parent identity that the same Codebase already computed in its current memo generation. It uses the existing full fold when the prefix is unavailable or the path crosses the selected bundle boundary. The walker, fuzzy matcher, sorted tree and output writers continue to determine the public result.

The language-neutral fixture covers a composed Unicode path, organizational and required folders, a bundle-owned subtree, and cold versus warmed identity construction. The independent physical `fast-glob` projection reproduced the expected folder IDs, file IDs, and URI components. [Independent evidence](🗑️generated/routes/search-artifact-parent-prefix-oracle.log)

The repository-gated native Codebase suite passed all 37 tests, including the warmed and cold ID assertions, existing ignore rules, and traversal cancellation. The registered successor supplied the public comparison actor, so the redundant developer build was cancelled before it compiled. [Native test receipt](🗑️generated/search-artifact-parent-prefix-green.log)

The qualified predecessor is binary SHA-256 `318d6b0176f324e5c9ca9881dd9e9f3ce2b2b43e36833841784f4ad49410626d`, source seal `cc960cabb08e79992acd35444590bb39f2d083e671e48bd0f6ad5d93ac680978`. Its three smoke commands produced their expected results, including the misspelled definition query. The selected successor source file uses the Rust 2021 edition and has SHA-256 `0537b42ceb352038fc6e54ab3747d621f500c5ff958ae98853bc32e2fb980f8f`. An initial compile refused a let chain and the implementation was revised before the successor captured source. [Predecessor smoke](🗑️generated/routes/search-broad-parent-prefix-smoke.json)

The first registered successor captured source seal `ec97813de36b403534399fd01cb5797e3d92300297d9599351ceee3bc10b4318`. The indexed record and captured physical identity source have the corrected file digest above. The Codebase crate compiled in that run. The release stopped before publication because the new Print leaf lacked a Cargo dependency. [First release run](🗑️generated/routes/d24f-cli-owner-repair-release.log)

The repaired registered release sealed source `27bcdbdecd9fc8d574b77bc1ab1196c512abde7b6df8d32c07a75d9f30d057f5` with the same exact search source digest. Its qualified binary SHA-256 was `58408191efb48a1dfe985f34ce549f2f4376c00e55cf2e6a333752cd2b661253`. [Repaired release run](🗑️generated/routes/print-leaf-dependency-release.log)

## Paired public comparison

The admitted macOS run used a physical fixture with 2,048 deep source directories divided between a plain tree and a bundle tree. It alternated the registered predecessor and successor for five measured pairs per command after warmup. All pairs returned byte-identical stdout.

| Public command | Median elapsed before → after | Median path acquisition before → after | Identical output |
|---|---:|---:|---:|
| Broad Search | 929 → 355 ms | 837 → 280 ms | 4,428,254 bytes |
| Broad misspelled Query | 565 → 357 ms | 417 → 194 ms | 1,329,830 bytes |
| Scoped definition tree | 27.3 → 30.9 ms | 13.6 → 13.8 ms | 34,276 bytes |

These are whole-release timings. The two source seals contain other changes, so the measurements do not isolate the effect of parent identity reuse. [Public benchmark receipt](🗑️generated/routes/search-broad-parent-prefix-public.json)

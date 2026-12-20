# Native active-line preflight

Actual native source admission stopped at unit 410 of 721, `semio-os-channel`, with 4,019 active lines against 4,000. The owner routine is `readRustSourceClosureV1` plus `rustSourceCountsV1` and the effective Cargo source boundary. The existing lightweight `limitsMeasureCrateV1` uses those same functions and can inspect a single crate without a compiler. A registered light Bun probe of the actual channel library returned `{"name":"semio-os-channel","boundary":{"version":1,"maxSourceBytes":262144,"maxSourceFiles":32,"maxActiveLines":4000},"lines":4019,"cfg":"host"}`, matching the observed failure at that instant. Its repair is separately owned.

The limits helper evaluates host and wasm cfg with default package features and silently skips closures it cannot read; it is an advisory maximum, not the current Cargo unit's exact resolved features, compiler cfg or generated-owner observations. The retained `native-stage-metadata.json` contains 920 metadata nodes and does not establish the failed run's actual 721-unit compiler plan or the order of its remaining 311 units. No exact remaining plan or persisted per-unit line observations were found in the bounded audit. Consequently no additional confirmed or responsibly ranked next blocker is reported. No Rust build, full graph scan or production edit was performed.

## Bounded advisory candidate scan

At the coordinator's request, a registered light Bun probe traversed the retained metadata's broad MCP dependency reach (914 nodes, including registry nodes), selected the twelve largest available live workspace lib/bin root files by byte size, excluding the already assigned channel crate, and invoked the actual `limitsMeasureCrateV1` for each lib/bin. Run `20261220T160738229Z-75631-okos87` reported the following active-line maxima, all under their 4,000 limits:

| Package | Lines | Selected cfg |
| --- | ---: | --- |
| semio-plugin-instance-ladders | 3,056 | wasm32 |
| semio-os-store-paged-one-item | 2,975 | host |
| semio-plugin-decl-emission | 2,013 | host |
| semio-os-store-snapshot-clone | 1,752 | host |
| semio-os-store-engine-bundle | 1,598 | host |
| semio-framework-pack-record-encode-cursor | 1,256 | host |
| semio-plugin-reactor-app | 1,184 | host |
| semio-os-store-engine-owners | 1,171 | host |
| semio-framework-value-native-receiver-protocol | 1,044 | host |
| semio-framework-value-native-receiving-frame | 1,037 | host |
| semio-framework-job-return-budget | 861 | host |
| semio-framework-value-receiving | 423 | host |

This is not a complete closure survey: root-file size misses smaller entry files that include large module trees, the metadata predates the current plan, and default features may differ from actual unit cfg. No additional exact blocker was found or ruled out.

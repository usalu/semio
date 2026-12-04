# Source Drift Retry Diagnostics

Inner retry and outer owning restart messages now describe the reported path as an input observation anchor; they no longer assert a peer edited that particular file. Typed ConcurrentEditErrorV1 retains its originating operation and detail, with control characters replaced and detail bounded to 240 characters. The diagnostic follows typed causes through exhaustion and the outer restart. Untyped errors do not acquire a fabricated detail. Existing reason/path/rank facts, retry bounds, admission and snapshot rules are unchanged.

The schema-first neutral fixture failed before implementation because its diagnostic was lost. Afterward `repo tools exec --light bun -- test` for `diagnostic.test.ts` passed 2 tests and 26 assertions, including typed input anchor, exact bytes witness, both languages, exhausted and wrapped causes, and the bound. The existing churn policy and independent Python replay tests passed 3 tests and 74 assertions. The two focused outer restart tests passed 2 tests and 89 assertions after updating their neutral wording expectations. An earlier broader name filter also ran three quick process tests; 4 passed and 2 stale wording assertions failed, and the two corrected tests then passed. No heavy build was run.

SHA-256 at verification:

- 8ad7c4f701ae31fb75d54b97785fdaaf4fe52c7ceac473f1add0071281715d92 🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🔣️.json
- 6d061e0837c3505d5f5ba08e4e49ef360b2c9c13ba26a6400f4c0b79bac8ea7c 🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts
- f3eddb64549149020cfeee16d4c644963647648a2a765cc41742c864a1c2ad22 🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧪️tests/diagnostic.json
- ef58fc14dd27d3d729573a76164e6be68d5e70e7820c8209978fb98bcf40a7fc 🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧪️tests/diagnostic.schema.json
- d0cb408f3b3c05b7908cdf42bef363dd3aac1256cb1c1e5dac0fe20e8ee0983d 🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧪️tests/diagnostic.test.ts
- 0f0a9d433e846ea36819d2da99e93275edbb3599fb10120e76190050c1512762 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🧬️schema/🔣️.json
- 8302832f777381fde85177ce168eb811d2a868c0b0f948c09580dc38db6437ba 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🟨️.mjs
- fbef67888736f0811b1b4dfbb47b8033aad573fa59afd2a1e0d6e5e8a9e852e2 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs
- cc60a948a59ccfffa0df1b5f6a6f2ededfeace76d400466382cd8536bc832eac 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🧪️tests/🔁️implementation-edit/🟦️.ts

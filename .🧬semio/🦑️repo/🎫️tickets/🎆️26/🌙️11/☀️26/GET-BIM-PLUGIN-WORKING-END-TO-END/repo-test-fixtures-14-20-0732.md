# Repo test fixture recovery, indices 14–20

All seven missing JSON inputs were restored create-only from g1-m20 after verifying each of the six distinct live test callers matched that peer byte-for-byte. The other checked peers lacked the files. Receipt 20261227T073136019Z-65448-8ipnkp. All seven parse as JSON.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/♻️superseded-progress/📉️pressure.json` — `e0c8eba2825b42caf43606a768ab022c49e42dd361b399c1318f844aaf31fe26`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.json` — `814cc55dd471434cc35c5ceb1fbc92dbc1fe212679390099d2eab63e96e25674`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.schema.json` — `8e21324225f1ce5edcb932f68b7b5f8160ceba60d7bbec51329602c1ad5cd2ca`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/diagnostic.json` — `6d45ef4f276f3844155214c500b8e011caeab51f82d2962de2a2c641bb206295`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/namespace.json` — `8289f1715697304064625e19eb67808aa421d71311c2810bb05a6d7c7e377119`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🔣️.json` — `3e8096a0b0dc401999c1b05a31f0bfababcca0c268cb5ec8f0816cb8bbdfe07a`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🔣️lookup.json` — `355230657a1b86f1fc085614ac1b406eec4fddf1d98e5a835195258627c9c4ba`

The retained Cargo diagnostic test passed 5/5, including its Lodash oracle (20261227T073208994Z-66480-4m0hns). Ajv validated the five lane-live cases against the matching schema (20261227T073200521Z-66315-b0ou5p). Stateful graph and cache tests were not run during the active release.

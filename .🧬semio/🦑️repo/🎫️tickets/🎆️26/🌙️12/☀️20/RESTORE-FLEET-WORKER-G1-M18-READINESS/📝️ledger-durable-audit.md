# Unpublished Ledger Against Durable Backups

Checked 317 ledger rows and 193 distinct path-and-digest pairs against the two verified durable backup manifests, then checked remaining pairs against their live path and standard shared blob path. Results: {'durable': 163, 'store': 13, 'not found': 17}. This is a point-in-time check and does not search every possible store or prove semantic reconciliation.

## Available Outside Backups

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` — `f379127c42cb7ffade25ecaf69698ef5d7c5defc5fa4dfea782e1410c39f612b` — store `/Volumes/semio-store/v1/blobs/f3/f379127c42cb7ffade25ecaf69698ef5d7c5defc5fa4dfea782e1410c39f612b`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📖️texts/🔣️.json` — `c10491c5c9e95f3201bc82ecccdcb848f1147423e2171cc313c980cca98f57e7` — store `/Volumes/semio-store/v1/blobs/c1/c10491c5c9e95f3201bc82ecccdcb848f1147423e2171cc313c980cca98f57e7`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` — `011704eac5c40bc234244038a4229f0e3a362cfdaec7f3f6782b622650ae256d` — store `/Volumes/semio-store/v1/blobs/01/011704eac5c40bc234244038a4229f0e3a362cfdaec7f3f6782b622650ae256d`
- `🧰️framework/Cargo.toml` — `53072519681a78899680283bd48da86eecc37511f904a05d38b8bb378edbf5c1` — store `/Volumes/semio-store/v1/blobs/53/53072519681a78899680283bd48da86eecc37511f904a05d38b8bb378edbf5c1`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/📓️intent/🔣️schema.json` — `9dd42f7975f30210c19f0cd1c6941f1559a7e8afe18293149ef4a706025d0bc6` — store `/Volumes/semio-store/v1/blobs/9d/9dd42f7975f30210c19f0cd1c6941f1559a7e8afe18293149ef4a706025d0bc6`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/dec20-native-retained-test-mounted.md` — `cd9d75662ee397b9c2858f1a95e317655c08baae8689349483e31ec280a4d140` — store `/Volumes/semio-store/v1/blobs/cd/cd9d75662ee397b9c2858f1a95e317655c08baae8689349483e31ec280a4d140`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/cli-preflight-boundary.md` — `c4716b91aad77ba0ba710a4a5a708935f95ef3402ecaac2e697689e7fae259c2` — store `/Volumes/semio-store/v1/blobs/c4/c4716b91aad77ba0ba710a4a5a708935f95ef3402ecaac2e697689e7fae259c2`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/📓️intent/🟦️.ts` — `55471ceda2ba6634061a9a464c32a917da7a7c4422f03c8825d0494960f3b6f4` — store `/Volumes/semio-store/v1/blobs/55/55471ceda2ba6634061a9a464c32a917da7a7c4422f03c8825d0494960f3b6f4`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/gis2d-current-browser-route-2026-12-20.md` — `ee08b13069ed20805edf778e4d7da4591ea9c3a2a68b06fab6faa004e13eb931` — store `/Volumes/semio-store/v1/blobs/ee/ee08b13069ed20805edf778e4d7da4591ea9c3a2a68b06fab6faa004e13eb931`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock` — `011df291fc21580d0970203bca611dc89cb541bee8b904b25695588905589a5f` — store `/Volumes/semio-store/v1/blobs/01/011df291fc21580d0970203bca611dc89cb541bee8b904b25695588905589a5f`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/effect-frontier-implementation.md` — `a5204ae6222cc3b02042300d1e448306d42e49a98b05642d832a50d6fa20d6ec` — store `/Volumes/semio-store/v1/blobs/a5/a5204ae6222cc3b02042300d1e448306d42e49a98b05642d832a50d6fa20d6ec`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/developer-launch-touched-paths.md` — `369c8a36074e52a31ee2ee0e8a07eecdaeea2ac53eca1cca8a0dc265fe68272f` — store `/Volumes/semio-store/v1/blobs/36/369c8a36074e52a31ee2ee0e8a07eecdaeea2ac53eca1cca8a0dc265fe68272f`
- `Cargo.lock` — `660d5a2bd2b52ff4d5e06d6de29cbc23c2bb974e8d2da7c2c3fb67c2a486f9c9` — store `/Volumes/semio-store/v1/blobs/66/660d5a2bd2b52ff4d5e06d6de29cbc23c2bb974e8d2da7c2c3fb67c2a486f9c9`

## Not Found In These Locations

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/replay.test.ts` — `fa432b73ec41578ead790cd009a47029f51040af2fff0a8e079617813935b951`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧪️tests/🪦️settlement/🟦️.test.ts` — `b4173620e7cc0c6e9f9517677a0f244d6055067666aa2b773083422a100b4e0f`
- `Cargo.lock` — `27590ef3cb4035bc820a56e88d7c35ad5ed93b02910b451c77242003ddd232de`
- `🧰️framework/Cargo.lock` — `4c14fac51b23c5965a67777f2f553b6ab910f2cbaa38ddd91f7091ae485d3d9b`
- `Cargo.lock` — `b9ea6393aefa80c6240e52397673271d4c80d2cf765635a6dc5fc31f7e0a54e3`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/🟦️.test.ts` — `5706d8e66d5ed197ed97b7b9153599561f4db347b9f4d5e800063f3790702b3d`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/🔣️replay-refusal.json` — `53392d9cd1d2635e70930b911adc21f1503bb8134b331f8345f3945c7544316c`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/completion.test.ts` — `cb232354c0f58bece3765d27824782948bbc6a5315bde70b39e8cd2e9afc68ff`
- `.🧬semio/🦑️repo/🚧️blockers/g1-m18.jsonl` — `ecd5c4a378fc29ccea924cf9762a1bfbb043e7db4c6579f5639c01aa330f5523`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🔬️raster-browser-workflow.ts` — `4c65bba35022800e8be5dd27af2fd96c55ec91ccaed9ff289bd71661c191b1bc`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/raster-verification-2026-12-20.md` — `9411139e226ebdbd23f265e7e618f12c53644179f6ce8cf70e970bf5701e43a8`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/raster-verification-2026-12-20.md` — `348bdf0bdfef4a19ef3d2c116d11d2c632cfd2538f97cadcefe2489abe13e48e`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/raster-verification-2026-12-20.md` — `837edf722d7a59bd612878fad325d1ce8f4cefde4f1ca828048045b03bc0d0ad`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts` — `a7fea370d9a1d7edee719d5ffa58ce02ae77880c764417b7e388af1c4b5977ca`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/🔣️completion.json` — `84be148c21ee5d1dd8a04fe91db096abe69f4d65e3b0f7e50b2ee8fa160c07bb`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts` — `97844d52887dd49b638ab3089893dba167aa154821de249695dbb9cdd89c25a3`
- `✏️s/Cargo.lock` — `ef16d5bdb1adcdc9201596076e3c2dbb26c1eb0a70e8521cf0bce5a0617215d4`

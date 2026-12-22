# Remote Availability Recheck

The replica listed 52 local-winner remote-loser records as not retrievable. A fresh read-only check verified SHA-256 and size for current files and fleet blobs, and SHA-256 for local retained files. 9 records had no match in these locations. This is a point-in-time check and does not prove semantic integration or availability in other locations.

| Origin | Path | Losing SHA-256 | Verified locations |
| --- | --- | --- | --- |
| g1-m14 | .git/objects/07/3b25e0e581b1985a9a3e7780e283cf944d818e | 5bf0f669d3ed7728d01d2556fb9141c7c19002b64275b3cd69f9421f3ff9a47e | fleet blob |
| g1-m14 | .git/objects/08/8f34e6311dd7a26bfc15510b703c403e040afe | a63bf3fe2beecf509f820e1177e0bfa4bcf78b12a570a1372316f077b7f718dd | fleet blob |
| g1-m14 | .git/objects/11/f1501c8838e9019a371cf6035b3ab26c150669 | b96d9dab5b8d0e3db315fd790904a6bd82c049d7c0209349aaf82263bd50e7ba | none found |
| server | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json | bb2f692ea8d8cdba115ca0ea33a367f765558bf8d0c2fc9d0dd410891a96e7c1 | none found |
| server | ✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock | 8efdd87dbee4c9fe8a453f69e0fdd6b4ea569476d551de7f14630b13653f5d45 | none found |
| server | 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts | c79ac9e99c3a23123796420416ae278891f8fcc60b1fdb790d6b15ea8caf2cd6 | none found |
| server | ✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock | dca12b75006e11528c0af238b8507300771736af4d0945126dc64b45aa69b915 | none found |
| server | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json | 270360cb4002e0c47f4a767c1b8660a44a9ef423c8fa6ff82f1e1210a313f99e | none found |
| server | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts | c0df83b7e5729a85d49d72692380e0c692a0f7df5b2d3e1f5e8865a7f0b3d541 | none found |
| server | ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock | 1c121d67faf7fe9b13f70cf609b2bfdc294df83ce21dac35336a4518b757ed72 | none found |
| server | ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock | bc8613019c315726de6b790bc0fab8c420cf8e4f0825846ec73062d568a3dc99 | none found |
| server | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🏛️reserved/🦀️.rs | 3b18b80e051301d75dd4a55465caf10bcf1d720d08a865b6d044b53f6dab8260 | current file, fleet blob |
| m14 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts | ee2dfb4c8ceb728c62525f790eb9cb77487bdb16cb909515444d5f4aa60bc108 | local retained file, fleet blob |
| m14 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs | 2d3ef31f55db221596dd169c12f9be7922705668592035b3b2ffa2c65409704f | local retained file, fleet blob |
| server | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs | e6906635435a5ff4ac95913981727847f9015b3b05eb0f27279748044d0a1eb9 | local retained file, fleet blob |
| m14 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗂️queries/🦀️.rs | ada9c3eae4373618ca6c65b5e9c8f17628f927be1d33885684491c173bc5ad45 | local retained file, fleet blob |
| server | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json | b7d740e76da81784fc7406276d8a4ac3bfe3f0799b14abf412e8f5bae0e1d89a | local retained file, fleet blob |
| m08 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs | 6e4fc548488fef225e05ee4931ca921a8fbec02626b1b3f3afed1063e6797f33 | local retained file, fleet blob |
| m14 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/📨️action-dispatch/🦀️.rs | b8441b25fe4402b878e9721ee3d21f5e6c2844feed263a5467ed5bf1dae2fbd1 | local retained file, fleet blob |
| server | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json | 49503df4f4b86ebecaae64fa131e4c1abeb198e16884b6a8fc6a1f068ef7850c | local retained file, fleet blob |
| m08 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs | 897d0f82f84b83d2a95046f9fe9a447d6c94e676095bf898c6f0afcdf1d213b5 | local retained file, fleet blob |
| m08 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️tool-records/🦀️.rs | 2f35dd3075d7dc425c2cffd4682867763c52231752a6c25216bff4c99fcc5216 | current file, fleet blob |
| m04 | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/footprint-sample.rs | db80b5902a3194e0444395b85fdea502a0479c25637410dc2f9512ebb7b82301 | local retained file, fleet blob |
| m07 | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/🦀️.rs | d830c8626fa2c032f3ae9a97d5fe16f29f4434f6afd07b1a523a83331a92f304 | local retained file, fleet blob |
| m04 | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🧪️tests/🦀️.rs | 356c9ac46a057304924f665c0e0b299959e200a083b9e656b0eaf1cc4cc068eb | local retained file, fleet blob |
| server | Cargo.toml | 74e1a9c3c5d1f199a0b7bfff6424957e072407e3f09b70eed3e65b326a12e2e8 | local retained file, fleet blob |
| server | Cargo.lock | aa9d1e49d43e284a9c9109d7dc3daf34c164d4eb80584513d93f4d0432e1e7e1 | local retained file, fleet blob |
| server | 🌎️hub/Cargo.lock | bc1e5501b1424322f8fdd317661c57598672ff93fc3ed96e9771e9537bc9e5ed | local retained file, fleet blob |
| server | Cargo.lock | a15f853bbb6c44b0d784c83f167150ad2cf79b5c518ec208055cb9e0fd4ad120 | local retained file, fleet blob |
| m07 | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json | 64f827cc17f437697d4fc017c90595a6b7569fc0e54399c53110752eea950e0e | local retained file, fleet blob |
| m14 | 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🧫️fixtures/🔣️.json | 6dbb99908aa1734e192f96b6a5d2b1fa38ba61efbd9b37f04bb03a52e193fe6c | local retained file, fleet blob |
| m04 | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs | 7641a0c56c04ec98f3ed9b44b9f63ae95cc0acac80ac0baeb273499a24aa4591 | local retained file, fleet blob |
| m07 | 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🟦️.ts | cb707ce6401e29958604220a3ce508569127b6c014ca90bed4abb9f6975c96cb | local retained file, fleet blob |
| m07 | 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧬️schema/🔣️.json | dbf1428439a13c647af04b244b3480bd542489fe3cf0c14ca5161a50e8a0ad86 | local retained file, fleet blob |
| m04 | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json | 5d332e0ecf00a2406d5676512dd5d2e5acfd3fa27ad5240b51424732b5745e65 | local retained file, fleet blob |
| m04 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🚪️entrypoint/🦀️.rs | 5c2d83a5119cb098a72283a7d21a58bee94ba2f0dec04cce7d04534173391ed5 | local retained file, fleet blob |
| m04 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json | c8d80d16ef769b4c7982caeeef9751ccbc6bf7eb2b5a671c694557045f0fb3a8 | local retained file, fleet blob |
| m10 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained/🧪️tests/factory-projection.test.ts | 1ef4abf1d1fef2cbf3990fab400ceffaa8068bd4ed2ada9fbfb65277a31c8055 | local retained file, fleet blob |
| m18 | Cargo.toml | d648b9a3deb0182a858c960891bb8206b6a83ccad83be27a677a7c45b3247f12 | local retained file, fleet blob |
| m21 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json | 5972b50410ebb4ce777fc52e13106a08b4703ebc606b6fcd2107711e796a1606 | local retained file, fleet blob |
| m03 | 🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧬️schema/📈️progress.json | e5ef99d36a06cb867748f781f12d97e37ef540d503e7ec6ec49e8ac32c47fe1e | local retained file, fleet blob |
| m04 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🧪️tests/🟦️.ts | 53f4c61ae6d70dfff669d60624c3d624817b627cd602b5c3261ea2c6a9933f5b | local retained file, fleet blob |
| m10 | 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🪧️render/🦀️.rs | c05e7347959ed35f1ddf570ee541d80d7813d5d165022f76520ff9e24abc5d67 | local retained file, fleet blob |
| server | Cargo.lock | 28fb66a9b8b2f23984fd16022e450974ec0e6fed0a64200a389754f1c676c52e | local retained file, fleet blob |
| m03 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🧪️tests/🟦️.ts | 369a411a72317f62e709f8509d3ba466e4714c802f5312fadcf2500b9d419ce7 | local retained file, fleet blob |
| m18 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts | 4ba11a09d109885747d9c183157b7a14a7fd97609d05cf80e2454af772abfac3 | local retained file, fleet blob |
| m18 | 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/🟦️.ts | bf229306400e5bdc4d32ff37069be4a1c4f5f83b1e5a5eff82ba9d400be2bf6b | local retained file, fleet blob |
| m14 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🛠️setup.ts | 9d2ddde91bf726d56310ead2662926acd62268bd8cf7f7708ee9e38df2892547 | local retained file, fleet blob |
| m14 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/ensure.test.ts | de99dbc966b5350ce56434673f2045922777a69a7f0373028111be3fb3603e99 | local retained file, fleet blob |
| m11 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts | f2111ecbb9c25f5ad3d9857cc321e3af371689ba3ec264740a42eab72d4bee81 | local retained file, fleet blob |
| m11 | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json | c2f85af4aa2bf24cbfac9fb1068519be2bc5d53bf31d91ccc47050e8f7934b1a | local retained file, fleet blob |
| server | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json | c473cc5b494fc6ab8025bc95639f2cdb7c471c8ce16f50d0c1838a87db595eef | local retained file, fleet blob |

No conflict was acknowledged and no retained content was overwritten.

At 02:49 UTC, current mesh source documents a read-only lost-round inventory and fetch interface, potentially useful for locating the nine missing historical conflict versions on their origin peers. The installed MCP fleet-mesh schema does not expose the `lost` verb. A CLI probe was cancelled before it reached the peer because its preflight entered a competing 2048 MB capacity wait; it therefore establishes neither support nor availability. The capacity diagnostic called the readiness install running, but a direct capacity query and its log still showed PID 81376 waiting; no admission was established.

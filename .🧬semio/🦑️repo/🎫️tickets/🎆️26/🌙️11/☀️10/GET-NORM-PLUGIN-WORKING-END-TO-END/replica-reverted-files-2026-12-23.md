# Live files that hold an older version which g1-m14 wrote over newer content

From `replica-reverted-scan.py`: 11927 puts of g1-m14 on 5307 paths since 17 Dec, 220 of them end on an older content; 53 are still so in live, 166 were changed again since (not checked for mixed content), 1 is gone. History read from 16 Dec; a version older than that is not recognised. Times are local. The newer content is in the store: `/Volumes/semio-store/v1/blobs/<first two>/<sha256>`.

## A. Old content of another worker, over another worker's newer content (16)

These are the suspicious ones. Framework Rust/TypeScript/Cargo files come first.

| File | Live is (old) | Newer content it replaced | g1-m14 put |
| --- | --- | --- | --- |
| `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🎛️command/🟦️.ts` | `d9e2a52373d8` of 20.12 07:35 g1-m04 | `cedade240fab` of 20.12 15:03 g1-m11 | 23.12 03:14 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/📦️completed/🦀️.rs` | `a02256fd8a20` of 16.12 23:31 g1-m17 | `a4f1f7b9c30c` of 16.12 23:31 g1-m07 | 17.12 00:19 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/📨️issue.rs` | `df8166346dca` of 16.12 23:31 g1-m17 | `33bb05b6d9c9` of 16.12 23:32 g1-m20 | 18.12 05:40 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/⚠️fault/🦀️.rs` | `4b272fab7f41` of 16.12 23:32 g1-m07 | `bd91aea79537` of 17.12 09:39 g1-m15 | 17.12 10:23 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦀️.rs` | `8add2f2e46d1` of 17.12 01:09 g1-m14 | `28d8d8f703cb` of 17.12 08:04 g1-m17 | 17.12 08:04 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🧪️tests/retained-overlay.test.ts` | `2d5260cf578a` of 16.12 23:19 g1-m01 | `87f486251b3f` of 17.12 05:04 g1-m17 | 17.12 05:04 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.test.ts` | `0f4538e6e44b` of 20.12 11:09 g1-m07 | `0627bb94b8cd` of 20.12 12:24 g1-m04 | 20.12 12:24 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph/🤲️reader/🟦️.ts` | `b0c3c6ac2362` of 17.12 03:52 g1-m03 | `delete` of 17.12 03:59 g1-m03 | 17.12 03:59 |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/progress-and-development-speed-2026-12-16.md` | `c462701d5c7c` of 16.12 23:19 g1-m20 | `c14b15fecaf1` of 17.12 00:09 g1-m20 | 17.12 00:09 |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/model-session.py` | `290997ade9b6` of 17.12 08:02 g1-m14 | `a3f299b46f16` of 17.12 12:14 g1-m03 | 17.12 12:14 |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️27/PREVENT-OUT-OF-APPLICATION-MEMORY-PAUSES-ON-LOW-RESOURCE-MACHINES/CODEX-PAUSE-DURING-LAYOUT-20261216.md` | `cabcd030a37f` of 17.12 08:45 g1-m17 | `7db938e28bf4` of 17.12 09:45 g1-server | 17.12 09:48 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏋️mutate-en1991-1/🥒️.feature` | `d137b183af02` of 17.12 12:12 g1-m08 | `756812e0c81a` of 20.12 12:24 g1-m04 | 23.12 11:00 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔗️.graphql` | `4d85513bcbc0` of 17.12 12:19 g1-m08 | `de18cc58314c` of 20.12 12:26 g1-m04 | 23.12 11:00 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🛰️.proto` | `8f118fe2c48e` of 17.12 12:19 g1-m08 | `2f1dac337b22` of 20.12 12:26 g1-m04 | 23.12 11:00 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔗️.graphql` | `631fe1f9585f` of 17.12 12:19 g1-m08 | `d7d09191882e` of 20.12 12:24 g1-m04 | 23.12 11:00 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📋️project.json` | `458551225498` of 16.12 23:19 g1-m01 | `9ae7ba0957df` of 17.12 01:34 g1-m03 | 17.12 01:35 |

## B. g1-m14's own earlier content over another worker's version (28)

Mostly minutes apart: probably ordinary back-and-forth of two writers. Check only where the two times are far apart.

| File | Live is (old) | Newer content it replaced | g1-m14 put |
| --- | --- | --- | --- |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧪️tests/🪞️fold/🟦️.ts` | `71fcc58c69cc` of 17.12 13:57 g1-m14 | `fb3e2e8bdce3` of 17.12 13:58 g1-m17 | 17.12 13:58 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/📥️receiver/🧪️tests/🔐️mounted-read/🟦️.ts` | `13ac8e329181` of 17.12 14:50 g1-m14 | `eaa8905c3bff` of 17.12 14:50 g1-m07 | 17.12 14:50 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🌍️hub-remote/📦️packages/🦀️rust/Cargo.toml` | `af7137e42b72` of 17.12 12:00 g1-m14 | `02821b583e98` of 17.12 12:01 g1-m20 | 17.12 12:01 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🔗️remote/🧲️native-driver/🦀️.rs` | `6c6276c20c06` of 17.12 12:11 g1-m14 | `905f6960944e` of 17.12 12:11 g1-m17 | 17.12 12:11 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪝️action-dispatch/📦️packages/🦀️rust/Cargo.toml` | `d29a9f25063c` of 17.12 03:12 g1-m14 | `01f133235295` of 17.12 03:13 g1-m07 | 17.12 03:13 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs` | `95851350ed92` of 17.12 08:07 g1-m14 | `ac8d035c0fa1` of 17.12 09:21 g1-m17 | 17.12 09:21 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/📖️archive-source.rs` | `a5256203f172` of 17.12 11:51 g1-m14 | `806c12b1643f` of 17.12 11:52 g1-m15 | 17.12 11:52 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🦀️.rs` | `772f4b462034` of 17.12 11:51 g1-m14 | `50c7b8a819c5` of 17.12 11:51 g1-m15 | 17.12 11:51 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌴️bin-06/🔬️unit/🔄️refused-reload-and-erased-close-demand-laws/🦀️.rs` | `8e61ea4fb5de` of 17.12 08:08 g1-m14 | `77eed73760b5` of 17.12 09:21 g1-m17 | 17.12 09:22 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🦀️.rs` | `274059bc8dc0` of 17.12 11:23 g1-m14 | `6400d07c8cdf` of 17.12 11:23 g1-m20 | 17.12 11:23 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/⌨️keyboard-and-palette/🦀️.rs` | `bdba49000f82` of 17.12 12:12 g1-m14 | `47da6b6ce7ef` of 17.12 12:13 g1-m03 | 17.12 12:13 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🧩️session-and-topology/🦀️.rs` | `f3ab848b16b3` of 17.12 12:12 g1-m14 | `8f9e4c70cc9a` of 17.12 12:13 g1-m03 | 17.12 12:13 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧩️session-and-topology/🦀️.rs` | `bac5357a21ad` of 17.12 12:05 g1-m14 | `dbe9415297ea` of 17.12 12:06 g1-server | 17.12 12:06 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📸️projection.rs` | `d7f5c0c79ffa` of 17.12 02:40 g1-m14 | `fcc151aff379` of 17.12 02:40 g1-m17 | 17.12 02:40 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📸️projection/📦️packages/🦀️rust/Cargo.toml` | `6f22efe5473c` of 17.12 12:14 g1-m15 | `4b863cbce339` of 17.12 15:13 g1-server | 17.12 20:33 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🕹️interaction/📡️live/🦀️.rs` | `365a378dab1f` of 17.12 12:37 g1-m14 | `57b492c1ee6b` of 17.12 12:38 g1-m11 | 17.12 12:44 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📦️packages/🦀️rust/Cargo.toml` | `c1e2b5a1b885` of 17.12 01:13 g1-m14 | `dfbde6d8c53e` of 17.12 02:15 g1-m17 | 17.12 02:15 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/🦀️.rs` | `2e9c34743a08` of 17.12 01:13 g1-m14 | `889409362f5d` of 17.12 02:15 g1-m17 | 17.12 02:15 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody/compiler_telemetry.rs` | `841a5eb6c26e` of 16.12 23:19 g1-m01 | `18b9115b1b71` of 17.12 12:23 g1-m08 | 17.12 12:33 |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/guest-rustc.sh` | `a807ea945b12` of 17.12 11:07 g1-m14 | `02b73dfc25e9` of 17.12 11:07 g1-m07 | 17.12 11:07 |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🧪️flow-surface.jsonl` | `2b72063021b5` of 17.12 02:22 g1-m14 | `e96b7ee1f428` of 17.12 02:22 g1-m07 | 17.12 02:22 |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | `a38520493e28` of 17.12 01:08 g1-m14 | `df3c8f407e07` of 17.12 01:08 g1-server | 17.12 01:08 |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🦀️.rs` | `0254a47d50b8` of 17.12 01:08 g1-m14 | `0505ebe07997` of 17.12 01:08 g1-m07 | 17.12 01:08 |
| `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs` | `b05419345007` of 17.12 00:25 g1-m14 | `35a9443fead2` of 17.12 00:25 g1-m20 | 17.12 00:25 |
| `🌎️hub/🏗️bootstrap/🪞️pair-blobs/📤️upload/🦀️.rs` | `df3aa495a900` of 17.12 01:49 g1-m14 | `58bf1ff1de0d` of 17.12 01:53 g1-m03 | 17.12 01:53 |
| `🌎️hub/🧩️compositions/📕️norm/🧩️component/🔣️.json` | `e6761e0db58f` of 17.12 03:55 g1-m14 | `cc1abefe0fbb` of 17.12 03:55 g1-m20 | 17.12 03:55 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧪️tests/🧫️fixtures/🔣️.json` | `af1b8fd83d32` of 17.12 16:18 g1-m14 | `b7ff3162d9c0` of 17.12 16:18 g1-m17 | 17.12 16:18 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🔋️energy.json` | `657f27d4b9b6` of 23.12 03:39 g1-m14 | `0a37f9804fe7` of 23.12 07:03 g1-m18 | 23.12 10:40 |

## C. Over g1-m14's own version (9)

| File | Live is (old) | Newer content it replaced | g1-m14 put |
| --- | --- | --- | --- |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪫️unmounted/🟦️.ts` | `8b479d2d47d5` of 20.12 02:44 g1-server | `5efb30ae0e34` of 21.12 02:02 g1-m14 | 21.12 02:08 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🦀️.rs` | `d499f2121499` of 20.12 07:10 g1-m04 | `7df11d4666c7` of 22.12 03:32 g1-m14 | 22.12 03:59 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🧪️tests/🦀️.rs` | `9ba8753b9cb2` of 20.12 07:54 g1-m04 | `32dfdac99878` of 22.12 03:32 g1-m14 | 22.12 03:59 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🪜️entry-lifecycle-and-retirement/🦀️.rs` | `ce01f275b71d` of 20.12 07:10 g1-m04 | `d751277e7f17` of 22.12 03:32 g1-m14 | 22.12 03:59 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-identity-timeout.ts` | `36b6f2d7b679` of 20.12 12:37 g1-m14 | `95a59ead2ada` of 20.12 16:56 g1-m14 | 21.12 09:53 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🧪️tests/mcp-identity-admission.test.ts` | `c86b969af35d` of 20.12 14:07 g1-m14 | `b4aa872b4ea8` of 20.12 16:56 g1-m14 | 21.12 09:53 |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/react-page/entry.tsx` | `0cb1b137404e` of 23.12 02:55 g1-m14 | `aa1bb8c56a7b` of 23.12 03:59 g1-m14 | 23.12 04:19 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪫️unmounted/🧬️schema/🔣️.json` | `36b805bbeea9` of 20.12 03:51 g1-m18 | `66d02ac24c5f` of 21.12 02:02 g1-m14 | 21.12 02:06 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🔣️.json` | `c2b25b1838ec` of 20.12 07:10 g1-m04 | `e492c0502b38` of 22.12 03:32 g1-m14 | 22.12 03:59 |

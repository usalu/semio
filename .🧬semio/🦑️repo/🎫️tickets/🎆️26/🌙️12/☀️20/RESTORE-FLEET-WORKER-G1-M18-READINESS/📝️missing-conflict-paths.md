# Missing Paths in Local Conflict Inventory

At the time of this read-only check, 25 listed non-Git losing conflict rows had no live path. Their recorded winner operations were {'put': 14, 'delete': 10, 'structure': 1}. The winner describes that historical conflict, not necessarily the current manifest; missing paths may be intentional deletions or later moves. No path was restored or conflict acknowledged. Read errors: 0.

| Path | Preserved digest | Recorded winner |
| --- | --- | --- |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/pinned_snapshot.rs` | `e40225aeb658c45d3745779ac9742b7ffc2484d6e7d026c83144bc7e1c4715cf` | `put` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/precheck/conflicts.new.py` | `d5035fb4ae7903ff2c9b802605554f8898d929601d1143c9b04e1166f1a857b7` | `delete` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/📥️request/🔍️inspection/🏃️execution/🟦️.ts` | `b8a9ae52dd08f108c42093112eb53315e45cf08afe5954b6e78e0266e6b2ec24` | `put` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/📥️request/🔍️inspection/🧬️schema/🔣️.json` | `a37951368892bbc538203ebddfbbc8a812c2482d468fbcb52232fe2e4eb6fc2a` | `put` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/📥️request/🔍️inspection/🧬️schema/🔣️.json` | `25aaf2f02cea3200cea78e217933ce4f14b5ea74d72066db0a1121394ffdede4` | `put` |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/✂️cut-stage.rs` | `e655ca81068836dd3c4576bfa35de95489789b99475e6b7f4b14bd2e00c3e600` | `put` |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/🧠️core/📝️bounded-text.rs` | `d0d2117aaea07a0347a939d6bdebb5adb5eb332cd513b398961cc811b40ebe63` | `put` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/layout-macos-clipboard-helper.rs` | `e0b53336ca18ec5c961936274c00390299d907edbd930fbe709d1866cd172df9` | `delete` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/precheck/🧪️refined-fixture/q1.txt` | `8203905b2dad20393c15209acb48ea239c02c858f900afbac97690708ccb7b56` | `delete` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/precheck/🧪️refined-fixture/q2.txt` | `b37ec7516654fbee9d206847afb98c4227fb6b609214312af207524fb8b8d2a8` | `delete` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/precheck/🧪️refined-fixture/q1.actual` | `ed43949a3c431c6ec8a84891ae9df608061f0983c43e248eb2593b21901c9b5f` | `delete` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧫️fixtures/🚪️entrypoint/🔣️.json` | `ba49a416dd739f3c8ce294e7f8390d2375d3f9b30c058c12c7f06fae9bdc678f` | `put` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧪️tests/🚦️startup/🟦️.metrics.ts` | `302d0a04519f78ff11c473235b3c249a1ec378e74397c2e8bc42dad034399535` | `delete` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🔭️claude-probe/🟦️.ts` | `b7121e102844b914fed6b2dec9117d9466c590a19b3f659412028177034fc6be` | `put` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/page-arg-probe2.ts` | `d78fb23b84ebf908a5b979a070a04a4ef462ef024699d3d2b77a7cf50caefa76` | `delete` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/page-arg-probe4.ts` | `3634e1712e4901e6fb06ac57bf8c94953719989e8875c7aeb7890dacb11d2d8e` | `delete` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/page-arg-probe.ts` | `0a399a4c0036948750e97e4f94c12c7cc2e2df5fccfd00011b5b2cbad0a237af` | `delete` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/page-arg-probe3.ts` | `9ac014b07536c2ec210b75aa74cf08c3bf1af7eb3be21b9fffb19cf9f1aa3f92` | `delete` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧫️fixtures/🚪️entrypoint/🔣️.json` | `7fd3cccb0f270f3172dacca2d0fcad26b8c6f06ab2669f362cd6ca6ad9ba02ea` | `put` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/🟦️.ts` | `ce04b11087bfbaf9df1d2eb4bf50201ca2702cd569e74f0a71212684a9e1f595` | `put` |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/🧰️workspace/🧪️tests/🔬️unit/🦀️.rs` | `23e57244fb3acc7c8bfbf804fb8415399a968da36083fddfdcd574fe777b8706` | `put` |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧰️workspace/🧪️tests/🔬️unit/🦀️.rs` | `c74d2224a9a703f588a5265409ce8e253b901dc8bd8e503605b636135a998a44` | `put` |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧰️workspace/🧪️tests/🔬️unit/🦀️.rs` | `f019f6b4f927bcee76b088eeb93a1c675ac6779b87371064f81aae35ebb737d1` | `put` |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/🧰️workspace/🧪️tests/🔬️unit/🦀️.rs` | `045c5d4fcaba757ee6cbad27865eaa1f3e430d26c392e613eb6a0bdb480df494` | `put` |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/latprobes/latprobe-093407-4.txt` | `cb459a653be8973a5e0f693efba29ea540f579661ba006b75e43f538fe2a9bc5` | `structure` |

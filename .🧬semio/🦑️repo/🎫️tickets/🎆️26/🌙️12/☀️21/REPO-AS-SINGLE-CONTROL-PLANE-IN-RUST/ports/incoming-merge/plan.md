# 🔀️ Incoming merge for the 36 files changed here and on another machine

Read-only against `/Volumes/semio-store`; no live file was edited. Proposals: `incoming-merge.patch` (against the tree at 12:36 on 2026-12-22; apply with `git apply`, which changes only the working files).

## ⚠️ Before sync is switched on

- For 24 files the newest text of g1-server is byte-equal to git HEAD: an old committed state, written as a newer event over later work. It looks like a bulk restore on g1-server (eleven files within 0.4 s at 07:33); whether that was deliberate is not established. A missing hunk does not protect our version: copy these files aside before switching on, and check them afterwards.
- The same holds for 19 more files outside the 36, listed at the end.
- Several hunks import files that only the other machine has (rows say which). Apply those after the files have arrived.
- `delivery.test.ts` under `unit-cache/🧪️tests/📜️entry` tests the old frame protocol and will fail with the proposal for row 3. Nothing outside tests imports that module in this tree. If the protocol is to stay, drop that hunk and keep ours.
- Nothing was built or tested. The patch was checked with `git apply --check`; the JSON result parses.
- Merge base: the text this Mac last held (its replica row). Row 14 (the `ready` schema) was merged on the event chain instead: the other machine started from exactly our bytes.

## 📊️ Numbers

| class | files |
|---|---|
| contained | 3 |
| contained (theirs = git HEAD) | 24 |
| merges cleanly | 7 |
| real conflict | 2 |

## 📋️ Files

| # | path | machine | time | class | reason | our sha256 at start |
|---|---|---|---|---|---|---|
| 1 | `Cargo.lock` | g1-m21 | 08:02 | merges cleanly | theirs adds lockfile entries and reorders dependency lists; no overlap with our new packages (regenerate with cargo after sync rather than trust it) | `4958fd8526c2412c8fe805f6af4e121ebfeb68669834914be687a5ff51886c4b` |
| 2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs` | g1-server | 06:38 | contained | theirs additions are all present in ours | `eda5522bbd1716d359ca06c37c1eeb6db4d0afbe0e28a6f43a5f781f8f18d8e3` |
| 3 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔐️compiler-delivery/🟦️.ts` | g1-m17 | 06:38 | real conflict | ours: deliver at most once; theirs: replace the frame protocol by an owner-supplied delivery that must be complete. Proposal: theirs plus our once-only guard | `321f72bc534a873a6559beba45691536c7ffe221311d7986b27b268ea6f83c76` |
| 4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts` | g1-server | 06:40 | contained | theirs code is all present in ours, which also extends the docstring | `efdb4bdcf2a60900a430e8e6064145723c1dd3b7eeea690adc536a0b32d8f817` |
| 5 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🧲️group/🟦️.ts` | g1-m17 | 06:40 | merges cleanly | theirs releases read sessions through releaseNxAuthorizerReadSessionV1 (needs g1-m17 read-session file) | `181364cc187c81ccc4a9d2f67415a0a8e75da45ce7a6e5779f33c7217eeac450` |
| 6 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/🟦️.ts` | g1-m17 | 07:02 | real conflict | both rewrote the same lock-scope test. Proposal: ours (matches the message this tree throws) plus theirs stronger "--bins" assertion | `4176d8a8c1fba97aaefbf79ab14cfd06b13f18c8583fcb87b7a5645e1c6ee31e` |
| 7 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts` | g1-m15 | 09:31 | merges cleanly | theirs keeps retained-unit credit across passes (needs g1-m15 storage-gate files) | `0989ec581051161cdc924d5977d95d4b46b03adf665d5b2fb9f4feb5767373e3` |
| 8 | `🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts` | g1-m15 | 09:31 | merges cleanly | theirs gives `open` an admission patience; ours judges queue tickets by writer age; both kept | `3e991a50a972939787bba9a5abf919138baf4436b219a8ba2bcae794896d4d4a` |
| 9 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts` | g1-server | 06:09 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way applies cleanly and REVERTS our work) | `2a4bb5efcdfd31a344c91fd31fca60fc3508ee4b893ee553a04a61f709453487` |
| 10 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` | g1-server | 06:09 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way applies cleanly and REVERTS our work) | `66965e79f7df6416c51664d9d81d0148bd2e25fe29b922bb9f0f86cd4c774e1d` |
| 11 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts` | g1-server | 06:10 | contained | theirs is what this Mac last held; ours replaced its one throw by a notice | `8092353a42a49ef1b047dad75edba2ac3ef6a257fcf918aa579dcf71fe59e4ee` |
| 12 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/📦️packages/🦀️rust/Cargo.toml` | g1-server | 06:31 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `94e0b530237e71667a151b0342b820402a90553452ca68906c11d29d1370e1a9` |
| 13 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/📦️packages/🦀️rust/Cargo.toml` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `e681e1a032bec4391508d9c5c6f6c6e8b7aa89d86fe2d1cb1bdb6378d6b0cfb3` |
| 14 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json` | g1-server | 09:39 | merges cleanly | theirs was written on top of exactly our bytes and only adds HeldStage, held stages and their texts | `a5588bbb15c416611eb8a3bad094a1342befb09cbba5d64e211669fad40b59b7` |
| 15 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🐧️linux/🦀️.rs` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way conflicts) | `bd9364532e5ffd66f1686f0c609a4b61d3eac68eabe87e1508c7163c9e569d48` |
| 16 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📋️rows/🦀️.rs` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way applies cleanly and REVERTS our work) | `afb1a2c87706502bdf8789ae2007cde198d7b884620aa3ecd4b88daed8984044` |
| 17 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/policy.rs` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way applies cleanly and REVERTS our work) | `a9bf477d91e801a53c74e286802275c5a1bdf747bfd6fcc8da3a95b290f2878d` |
| 18 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🦀️.rs` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way conflicts) | `2cdae31ca7cc7479498a827054b2be8b260bccad556b43f6fec2867b024b2487` |
| 19 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/🦀️.rs` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way conflicts) | `a3f515fe77c06e5b51e2ff48bb3605805ad6562b07a464023bf7979a29a1c243` |
| 20 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way applies cleanly and REVERTS our work) | `332301a68c9ab27b875a88a5b80e46ff5a791cffbea09c51b9369073fc81793f` |
| 21 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way conflicts) | `45624a5c105e5592d6d1b2882578cc487d9c28949d4372e1b744cd8ec834563e` |
| 22 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way applies cleanly and REVERTS our work) | `56feb70fdd3232a9ea98a1f3bd44582acf987247e689d34cf09a3974c5ff5229` |
| 23 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way conflicts) | `88714502b78ceeba0e0dea3208175493ae60ed26713da636e705ccbb317e145e` |
| 24 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way conflicts) | `219c9cddcd1d89acf423a85f8c16d002a49aa5c20db9bd4fa16d7509408ccd08` |
| 25 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🦀️.rs` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way conflicts) | `00dd69bdc05cbb848a4d4eeae1346945f08b252809dd91fbca0b41d2101a9f24` |
| 26 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🎟️admitted/🧪️tests/🦀️.rs` | g1-server | 07:33 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (a plain 3-way conflicts) | `36eda3665caa53459a726812a11ef5fa66cb9522f7795dba43ba7445695d0b3b` |
| 27 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml` | g1-server | 11:31 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `224901c814b8452d144f5bd93a03206550a4cc79c25438f1fdb97566ca2e9a85` |
| 28 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/📦️packages/🦀️rust/Cargo.toml` | g1-server | 11:31 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `89327b26e5642613be9263329c9833e71838361136c05594c9a0b0072f295142` |
| 29 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts` | g1-server | 11:21 | merges cleanly | theirs adds held stages and the reinstall brake; ours writer-age liveness; both kept (needs g1-server ✋️holds files) | `071cc5c24833e938f9213254def065b181b5a02b0f06898c49bcc1fc52d88bf0` |
| 30 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/Cargo.toml` | g1-server | 11:20 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `b410cf3a3a8fa2285dbec75e7cedfc5549fc317cb707823933ab4050ab99fa26` |
| 31 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/📊️status/📦️packages/🦀️rust/Cargo.toml` | g1-server | 11:31 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `f4f91854a11cc4327fc7153a30575ce67228ce689d9074abdc5f622a8456edf4` |
| 32 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/📦️packages/🦀️rust/Cargo.toml` | g1-server | 11:36 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `c2e2727dcea5f111d8af993ab8bdce1dc39e9a5abd7da8314416b09c1e09db55` |
| 33 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛰️ensure/📦️packages/🦀️rust/Cargo.toml` | g1-server | 11:36 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `0c7d235bebfee05b718d5df51f1e03310cb8913ecd6d5d4b951a8025836c68e1` |
| 34 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml` | g1-server | 11:20 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `de8c7ea19649654bdc8936187f438172de0a42a83c4f5edade9469d0dd9632d6` |
| 35 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts` | g1-server | 11:21 | merges cleanly | theirs applies the reinstall brake to sidecar children; ours signals recorded processes; both kept (needs g1-server ✋️holds files) | `98f932f278772d4bbbb96a9805f833d1167226f9dc30f0226da724ff905a20fa` |
| 36 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📝️todos/📦️packages/🦀️rust/Cargo.toml` | g1-server | 11:36 | contained (theirs = git HEAD) | g1-server holds the committed text, nothing new in it; keep ours, no hunk (theirs = our base) | `3d8110194e0600d870a34dadfd43509f9a799833e970130bb5a8e81970c5d11b` |

## 🕳️ Outside the 36: g1-server newest = git HEAD, this tree differs

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/policy-sized.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🤲️lend/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧪️tests/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🍎️darwin/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🐧️linux/🎛️controllers/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🙋️asks/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🙋️asks/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⌨️main/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📖️process/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/reap-concurrency.rs`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🪦️warden-note/🦀️.rs`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/⏳️waits/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🐧️linux/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🪓️termination/capture-text.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🦀️.rs`

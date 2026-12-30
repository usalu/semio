# VDI inference dependency repair

The held a665 Base WASI compilation reached the VDI inference crate and failed E0432 for its two unconditional imports, `semio_s_artifact_norm_vdi3805_inferences_check_evidence` and `semio_s_artifact_norm_vdi3805_inferences_sheet_checks`. Both adjacent Rust packages and the VDI workspace dependency entries already exist; the inference package manifest did not declare either. Its direct dependencies now name those workspace owners.

The TOML plus SQLite owner-identity law failed before the edit (20261221T021538844Z-85536-g63dya) and passed afterward (20261221T021554061Z-86122-7cr7xo). Each dependency of both owner packages has the same unique name, version, source and checksum in the affected three locks (20261221T021633701Z-87932-8aceiv). The VDI lock needed the two edges; Hub and fixture-sweep needed both exact provider rows and edges. Independent TOML plus SQLite verification checked all six edges and provider rows (20261221T021654409Z-88746-o0fp86). No other visible Cargo lock contained the consuming package. The real corrected compile remains pending; these checks do not prove Rust compilation or Describe.


## Separate VDI helper crate visibility

Base cut e9be73ce92b62a968c44ffcf9d7e06305ef79e9a5f15f9d9bfa2621791d09ef2 reached the newly linked sheet-checks crate and failed with 323 unresolved helper diagnostics. The evidence helpers and sheet-check entry points still had parent-module visibility despite their existing owners now being separate crates. Cross-crate use was checked in runs 20261221T035258888Z-38547-zycncm and 20261221T035306121Z-38896-q8eced. Promoted only the 22 used evidence definitions and two used sheet-check entry points; internal nested visibility remains unchanged.

A SQLite-backed source law failed with 24 missing public definitions in 20261221T035426335Z-40832-2c4uwt and passed with zero in 20261221T035447942Z-41351-8ikdgo. Pinned rustfmt parsed both source roots in 20261221T035448351Z-41352-uv0xk6. Full native and WASI compilation remains pending: managed Base successor session 95606, generated transcript base-vdi-public-owners.log.

At 03:47:38.561 UTC the live inference manifest reverted byte-for-byte from 8ddd86d1626e4… to b208c53f307b…, while watched other manifests and Hub lock remained identical (watcher 20261221T035639763Z-45046-sl6gws). Base session 95606 correctly refused the missing direct dependency before capture. The two exact rows were restored under a fresh read (20261221T035641951Z-45181-y4480k); successor session 54608 uses the live, staged, and frozen custody guards.

Base successor 54608 sealed source 9619d8970210bbe1a06d37d72b4391e1acbc88852dac9f46b717acd76cc2fe0b. Physical custody verification 20261221T040500556Z-60670-nhhus0 confirmed all 24 public definitions and both direct manifest dependencies. Actual WASI Cargo has started; compilation and Describe remain pending.

Base 76198 again refused the byte-identical b208 manifest before snapshot after waiting in capacity; the ISO and VDI implementation source owners remained unchanged (20261221T044954470Z-13680-27olx1). The two direct edges were reapplied under a fresh read (20261221T045107508Z-17977-lozm6l), and guarded Base successor 73258 is queued. Play source 4f562a0d is a separate witnessed journal capture rather than a retained checkout ledger; the exact Base issuer requires the latter. The only other retained checkout comparison lacked both current ISO corrections (20261221T045034094Z-15805-bzwbd4); it was not used.

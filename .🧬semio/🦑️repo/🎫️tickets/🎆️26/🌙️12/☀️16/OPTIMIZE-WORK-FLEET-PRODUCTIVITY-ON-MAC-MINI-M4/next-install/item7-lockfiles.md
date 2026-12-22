# Item 7: a build never rewrites Cargo.lock or Cargo.toml

Built and tested in the scratch clone only (`scratchpad/next-install/clone`). Nothing written to the live tree, no git writes, no tickets touched.

## Where the rewrites came from (evidence)

Source: `item2-evidence.tsv` (lockfile class, 86 rows) plus the read-only fleet journal `/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl` and blobs `/Users/Shared/semio-store/v1/blobs/`. Scripts: `item7/scan.py` (journal neighbours and sets per row), `item7/sites.py` and `item7/callee.py` (spawn-site search).

1. **Ping-pong between two lock versions, not stale replays.** The root `Cargo.lock` went back and forth between exactly two contents, V6 `7f565f86…` (always g1-server) and V8 `c64f407d…` (always g1-m07, g1-m02, g1-m11), 30 times from 21:23 to 23:07. After that it did the same with V9 `7cfa44d1…` (g1-server) and V10 `e6320c24…` (the workers) up to 00:03. `🧰️framework/Cargo.lock` did the same thing from 21:12 to 00:09. Each write named the other's version as its base.
2. **What differs is only path-crate edges.** `diff V6 V8`, `V9 V10` and `V1 V0` show the same three lines: the server lock has `semio-framework-filesystem-workspace` and `semio-framework-process-owned-child` as dependencies of `semio-framework-repo-native-tools`, and the workers' locks have `semio-os-mcp-inference-hub` under `semio-os-mcp-tools-gateway`. No registry or git row changed.
3. **The cause:** g1-server held unpublished edits to `…/🏗️build/🧰️native-tools/📦️packages/🦀️rust/Cargo.toml` and `…/🌉️mcp/🧳️gateway-tools/📦️packages/🦀️rust/Cargo.toml`. Both were published only at 00:03:24, which is when the root-lock ping-pong stops. Every build on each machine re-resolved the lock from its own manifests and published the result. The code that did this is the **path-only "minimal refresh"** of the lock ensure step (`cargo metadata --offline` without `--locked`). It kept any rewrite that left registry and git rows alone, and it ran in every build path that does not do the explicit lock step:
   - `repo cargo` lane hook `ensure_mutable_lock` (Rust `🛤️native/🔒️lock` `ensure`, refresh=false), on every `repo cargo` call without `--locked`;
   - the TS twin `ensureCargoLockV1` (refresh=false), used by the native build (`ensureCargoLockCurrentV1`, `settleHubLock`), unit capture, and Cargo owner preparation (`refreshCargoLockBeforeAdmissionV1`);
   - the **remote-execution requester** (`📌️pins/🔒️lock`: `repo cargo -- metadata --no-deps --offline` without `--locked`). Its own docs say it "brings Cargo.lock up to date before the request is pinned". This is the g1-server path: the group server pins fleet requests.
4. **Cargo.toml writes:** at 19:31:08 g1-server removed the member `🪶️sqlite-snapshot/🔁️transfer/🫴️receiving/…` from the root `Cargo.toml`, and 0.6 s later wrote that crate's `Cargo.toml`. This is the build-time **membership heal** (`healCargoMembershipV1` in `prepareCargoWorkspaceInvocation`, which does `publishMembership(…,"write")`, plus the duplicate-entry rewrite in `discoverHealingV1`). The two m04 `Cargo.toml` rows at 07:04:10 are replays (base = own sha) from the m04 blind-writer class, not builds. The continuation `Cargo.toml` at 01:11:26 is an edit/undo pair.
5. Plain funnels also ran Cargo without `--locked`, so Cargo itself would rewrite a stale lock: `routeRegisteredCommandV1` (used by `runOwnedCommand`, `captureOwnedCommand*`, `runRepositoryCommand`), `runBudgetedTestCommand`, `captureOwnedProcess`, `runCmd` (cargo relay), `runProbe`, `runLawProcess` and the hermetic `capture`. Only `runToolV1`/`runToolSyncV1`/`startToolV1`, `repo tools exec` and the native admission sealed the arguments.

## The rule as built

- Only the lock step writes. `repo dependencies lock` (`RefreshLockScript`) now runs, after the Bun lock, `lockCargoWorkspacesV1`. That function drops repeated member entries, refuses findings that need a human decision, writes each owner's `members`, and runs the full `cargo update --workspace` refresh (`refresh: true`) on `--all`, or on the Cargo owner whose directory `--scope` names. `refreshCargoLocksAfterDependencyEditV1` and the private `repo stage lock` overlay stay explicit lock operations.
- Every build path only checks. `ensure` (Rust and TS) without `refresh` probes with `update --workspace --locked --offline`. It may fill a cold registry once with `cargo fetch --locked` (which never writes the lock) and probe again. A lagging lock fails with this message, which names the lock file, the manifest edits and the scoped lock step (see "Coordinator additions"):
  - EN: "The lock file {lock} is out of date with the manifests of {workspace}: {changes}. A build never rewrites a lock file; update it with the lock step: `repo dependencies lock --scope {scope}`."
  - DE: "Die Lock-Datei {lock} ist gegenüber den Manifesten von {workspace} veraltet: {changes}. Ein Build schreibt nie eine Lock-Datei um; aktualisiere sie mit dem Lock-Schritt: `repo dependencies lock --scope {scope}`."
  - A membership drift is refused the same way (`membershipOutOfDate`, naming the `Cargo.toml` and the finding count) instead of being healed.
- The path-only refresh is gone from every build path, with no legacy layer: `refresh_arguments`, `cargoLockTextsV1` and the `"diagnostic"` capture of the lock port. The path-only rule itself (`pathOnly`, `path_only`, `cargoLockPathOnlyV1`, `registryChanged`) now lives only in the lock step, as its determinism guard.
- `repo cargo` hook: `lock_preparation` returns `(check, registry)`. The lock is checked for every Cargo command except the lock operation itself, whether or not it carries `--locked`, so the user always gets the bilingual refusal.
- One seal for every funnel: `lockedProgramArgumentsV1(program,args)` (TS) / `locked_program` (Rust). It applies the schema policy (`--locked` before `--` for lockfile-reading subcommands) whenever the program's file name is `cargo`/`cargo.exe`. It is applied in the funnel, test execution, owned capture, `runCmd`, `runProbe`, `runLawProcess` and the hermetic capture.
- Remote-execution requester: `repo cargo -- metadata --no-deps --offline --locked`, check only. It refuses the request (kind `refused`, EN/DE detail) on a stale lock, and also if the lock digest moved during the check. The `refreshed` kind is removed.
- Schema-first: all texts, the lock command, the Cargo program names and the new `SpawnInventory` definition are in `🧷️locked-arguments/🧬️schema/🔣️.json`.

## Oracle / vector test of every Cargo spawn site

`🧷️locked-arguments/🧪️tests/🗺️spawn-sites/`:
- `🔣️.json` is the inventory: the scan definition (roots, skips, two regular expressions, lock flag), 15 sealing routers (callee, file and seal function), 4 named exceptions (EN/DE reasons) and 82 sites (path, callee, subcommand, literal lock flag, count, role).
- `🟦️.test.ts` checks four things: the schema; the TS scan of the tree equals the inventory, which equals the Python oracle; every site is `literal`, `sealed` (its router file imports and uses the seal) or a named exception; anything else fails. So a new `"cargo",["build",…]` spawn without `--locked` through an unsealing callee fails the test.
- `🐍️oracle.py` is an independent stdlib walker.
- Scope limit: only literal `"cargo"` program sites are inventoried. Spawns with a variable program are covered by the sealed funnels (`routeRegisteredCommandV1` and the others).

## Changed files (base = live tree sha256, unchanged since the start; new = clone)

39 files: 34 changed, 3 new spawn-site files, 1 new `changes.json`, 2 deleted (`capture-rollback.*`). `path-only.json` is back to its live content, so it is not in the list.

| path | base sha256 | new sha256 |
|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧬️schema/🔣️.json` | `7c7510b7c42d1945a644ba91e7ce260e44fa79606267fa8376b0feafcb76fabc` | `ac4d54d476e210c6675c907ed4712f95f160d25e450990ff445fae2e81618f4d` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🟦️.ts` | `9a997710dd34dfa50106270fcf74f882d3787408a5973aaa838b8cd15e4fc93b` | `89065c2df6d9d6a6b21335d696b0262b707d0e6fc8c08f5a6120a0a0ad6dda64` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🦀️.rs` | `171e96b689c6d6cfd12054d2b5049c26039b7f2c338ba14ad12ed34e32729ea7` | `c02a177ef8e1110f0b90b43d2c8b914f70fba7b83fcb9a1d8310f198d9eb20ee` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🐍️oracle.py` | `5fe0d82df99b37e197bd28a4f9e54b7aed85499aa04f411bd8fdc64019eea042` | `825790bb249badbf08e8cbd7aa5b31ec26061e48eb37da9a509e0285c76c5449` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🟦️.test.ts` | `9793b2dde2396a8c41be8795cb4a825e731552f4ef382cef7cf1ac5c4d5b6aa7` | `57ef110a532a3efd5bce5da7774907cb3ec2124123379cd79cabfdca23efc611` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🔒️refusal.test.ts` | `263fbd4f81ca3ec36e48de3d07ff2919ad6b320d6ba75230c13ad512df9d2824` | `bebb39aaddc3cbaf62be2a888baf20aa6fb84774983a62258108c0074ae656bb` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/cold-registry.test.ts` | `c394e306b65d46b96697aa12c18fe3ae0fa0ccab1b988c7c1989e0ea42b67556` | `1e0aee17550393121cc2b3642be2c551c69c57c643e541be1ede0cd55800b8c2` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/capture-rollback.test.ts` | `4d27248fcb03d727f12987e4afa455ef0c99aff94870a3368cae72033f58353c` | `deleted` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/cold-registry.json` | `14fb3c8fa187c762707eb08332155bde8964f525ad07c8c50fa9c572c7265375` | `4a0a46b1591448065d1d05e33e1bcf597210fd4311cb9411aabae59ba3079f74` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/capture-rollback.json` | `4b0c96c7ae4d889d73fe9f659df6e9ec60fb9c4b8e9a6f445ac88efdbbabe52f` | `deleted` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts` | `75b2d34658525813209f8f96748a47f4037b71e1f6d5ded9a72cfb1044aed37d` | `31950b5b7b11d3b29e12335ae90a735df9fed083c38991da7767dabd29d77519` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🦀️.rs` | `419d461ffd2ab494f34ba69a633a46be524a6500f5690e5f33910782b8970e20` | `3bd2dc475b4c17ae289ef40ce8b7122bee657963e28b083389400d24d54992ca` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🧪️tests/🦀️.rs` | `1b2a8e36ebc10c1bd457568f7222f20f6c941e2602942b68f776c819ccd14e5a` | `24e30ddf7f45cda78854afb16fba7a7df5578538884e747196008a3fb67547ea` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts` | `0e5b9bcff572270fd40cf5b789fd3083722881eed7474e74455d4d46976dc312` | `76e149cfde31e530956a7ce7809b2645826d99bfbe2a8f0080de05a376cb9a5b` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts` | `99220e3421b96f97df6a0231f125bd475b3708b3dbd9750dff0c8f014d66a004` | `82d884c8d6201ad99f043f66d6c135ea7bd323c21e5252d407e45735707042fd` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🧭️membership/🟦️.ts` | `2860a2c4c638b1ec59eb4c924ebef1ff35c0528fbebc6a230512f604921e020d` | `849528b162b155cf8c504c3eb6758fd2e334f98eb432ab256082b0378bd3a567` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🔐️lock-refresh/🟦️.ts` | `08338d7dc9e72ed8d95ea157c77717be77c0806a8ea6b4777cfcdede9b1533b3` | `aa67e1a60d4364ac26c506e5ca7a24f321406623a67e0cd4beb83bc2358371d6` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs` | `abfb0d5cd9614d1fc03dd7089057ed499cf216acd658146998815e08871fe894` | `04286fcae983ca4f68c4242b9eb720afa59557be1f2a45f2cd51a54085fa640d` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🧪️tests/lock-preparation.json` | `85df098eb539a180fcd8b1d9968431199f214695bdcc17fbd6948764e671a50e` | `0ff2357bb8381032072466c4a99c63553ca7a95cbe698baf914cc6ae1c19f8c4` |
| `🧰️framework/🔨️modules/🏃️process/🧰️tools/🔌️funnel/🟦️.ts` | `8d2d17e5fc3c5199189d5467f50aec8f51823317324bfd8bcaa8c18ca40dd86b` | `08bb1b7350d2aed2dedab734e7aba42ac38f48e8323beb12ae3cef7f2bffde21` |
| `🧰️framework/🔨️modules/🏃️process/🧪️testing/🎛️execution/🟦️.ts` | `4b1991be723cc96dc453f6f2349a3f13acb09fd0f830a2ecae27105da59228a6` | `fe04df3c0ddb661d4ebf7c00f4063d7518d17f1c6c2c78bcc13cbb646ff7cc5b` |
| `🧰️framework/🔨️modules/🏃️process/📥️capture/🟦️.ts` | `643d011705e8f1424f35edf29f4fef5a60f036242694914f5c6e0574c6b2899d` | `686dd5e923117a6ee491ba80908b57ea7e0a053f8e1c0a8d38db51dfa436df71` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/⌨️commands/🟦️.ts` | `f4327371d48c5baf546f1aa18a7aad2984eff95d6559dc43311c61b4565ac14a` | `4e717ad441e7d4a5c0b1a280c60da7579a853ac4a9866d0c1a758656fd1ea970` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏞️task-view/🧱️hermetic/🟦️.ts` | `485a6cb8c61b27f3ded53a2499715bf6ac69ab77aeba829f73f88b471ebdd4f6` | `a27026f728fd53e49a9d1c6e4df9534177b8d8f766e1a32d15eeb48871665355` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🎯️acceptance/📋️orchestration/🟦️.ts` | `010069dbf1d9c9e9e31ec7c74f32f4a7c0b4902a14c9dd1d96bc671ecc8ecdec` | `df64a87c1e2485fd7adf5585b0dd110f20384bbaf39dae301cf185c0df07cbe0` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🟦️.ts` | `9ee359ecd0e225f92237f39ed7568a66fe335abd8779f484f9f0fb1cf25c1d8e` | `f7d717922410bb472935c294209dad730b270f3163b9b5d53d49f4168f6b1737` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔍️probe/🟦️.ts` | `64f0d2c01bbd153e14726553ee9b83322b2b7114a73e5ff0f7fbc2cac750a0a9` | `19e5b4d01c31434d75e065c4ba17e9d94e0ab2e16a8ac854586ea4272a963870` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔄️refresh/🟦️.test.ts` | `ce87ff61944c6f32fa0b076cfc2efd10315c7318d0da551022c726b8a6dc903a` | `2e28350a429da49916a89c0d4e750bb9d757a5b7b2ad81f54fa8beaeda3c5323` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🌱️rust-host-lock-seed/🟦️.ts` | `c465f7dd734be502be1da8a6754035aa9027e086773726ec5727691ec3772217` | `28166802d36ee22195ec6315862a84de82614800f3e05f85a7a7a31574264750` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📌️pins/🔒️lock/🟦️.ts` | `e0c0845ad0d0092318ef5aafd2ce7a8a30e4019779e1a682ef52fb452923114b` | `f7e6e4973df9812225e850d13ad07790242f5d97c61042808cd983354b496e0f` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts` | `472b172ebba401e039d6179761729965ce2a4a94487a41d8c2ab83c0bb5b30ad` | `07a1296a83f939e8e52ad3adc92a07954618e6a54865495258d649320c193de0` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts` | `dc4b842a22862fbf6582729733b346d2f56c60acb7292150c67e15ca4103a70c` | `e5a44e9672360c6c3878c01177964916b4972d0c85ec80312063fe568bda6f45` |
| `🧰️framework/🛍️products/🦑️repo/README.md` | `2b70754abeff8abd74f247a0dfe9ef4bf7943e981118df728a1b1d06955db29d` | `2ce231a1ed82bb9acc804f337ae5265d6ae1d20ec23584c006bddf1ade995361` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🗺️spawn-sites/🔣️.json` | `absent` | `d14b52aa2a30376f181e38efa50257fc5911b5113c1b2e6a90c5af6006c12951` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🗺️spawn-sites/🐍️oracle.py` | `absent` | `4ce3e1551650ff7f0e9f9b6815edfdca99739524c761deab85fb9ee36a5add6a` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/🗺️spawn-sites/🟦️.test.ts` | `absent` | `49bec8001e00259d8290a3a0068f1f9f40d622eb72c2404e161321923cf16c6a` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧪️tests/🧫️fixtures/recovery.json` | `b0ab435a3a446f9091fd273ccb6e09669dabe4147daaea29ead7fc4180283d55` | `57194b25c1b6b2ca5f00f0ceb3de485867f3d8c755a6826f84233d006fb79707` |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/changes.json` | `absent` | `97968ee8d886e289f3680279ab6c60a44611dcc791d9319c832b637c57af33ec` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🧪️tests/🧫️fixtures/🔣️.json` | `0af8cb36070a93ba0e2a38540442a35a4a318c2b446459ff660296274b0507ef` | `650ce31d5211e0a3da542aa125be028310581987140649926aa20bc5f62d6fc6` |

## Coordinator additions (after approval)

1. **The stale-lock refusal names the edit that causes it.** After a stale probe the build runs `cargo metadata --no-deps --offline --locked` (no resolution, no write). It compares each workspace package's declared dependencies with its lock row, and the members with the lock's path packages (`cargoLockManifestChangesV1` in TS, `manifest_changes` in Rust; shared vectors in `🧷️locked-arguments/🧪️tests/changes.json`; independent Python line-reader oracle `🐍️oracle.py changes`; sorting in UTF-16 code-unit order, with a vector that separates it from UTF-8 order). The refusal lists each change:
   - EN: "`ws/tools/Cargo.toml` (tools) adds the dependency `child`"
   - DE: "`ws/tools/Cargo.toml` (tools) fügt die Abhängigkeit `child` hinzu"
   - It also covers `removes the dependency`, `adds/removes the member`, and "a registry or feature requirement changed" when no edge differs.
   - It names the scoped command `repo dependencies lock --scope <workspace dir>`.
   - The membership refusal is also scoped.
   - `repo dependencies lock --scope <dir>` runs the Bun part only when `<dir>/package.json` exists, so a Cargo-only scope works.
2. **The lock step is deterministic.**
   - Inputs: Cargo's path resolution depends only on the manifests. The lock holds no absolute paths, Cargo sorts its rows, and dedupe repair is a pure function.
   - The one machine-specific input was the registry: offline index state, or the network and the moment for the online fallback. The lock step now keeps its result only when every registry and git row (name, version, source, checksum) was already pinned before; pruning is allowed. Otherwise it restores the lock byte for byte and refuses in EN/DE, naming the crates and the explicit one-time registry resolution `repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path <manifest>`, run deliberately on one machine.
   - Any failure of the step restores the previous lock, or removes a lock it created.
   - A lock that is already current is never written: the probe passes before any update. The outcome is `current` when the bytes are equal, `refreshed` only when they changed.
   - The same applies in Rust (`🛤️native/🔒️lock`) and TS (`🦀️cargo-workspace/🔒️lock`).
   - The Cargo `members` write was already a no-op on equal content; it is now tested.

Tests for the additions:
- Real cargo (TS `🔒️refusal.test.ts`):
  - editing `ws/tools/Cargo.toml` to add `workspace` and `child` path dependencies makes `cargo build --locked` fail, and the build check refuses in EN and DE naming `ws/tools/Cargo.toml (tools)`, `child`, `workspace` and `repo dependencies lock --scope ws`, with the lock byte-identical;
  - a new member is named as `ws/Cargo.toml adds the member fresh`;
  - two independent copies (machine-a, machine-b) with the same manifests produce byte-identical `Cargo.lock` from the lock step, with no temporary path inside;
  - a second run returns `current` with the same inode, mtime and ctime (no write);
  - a scripted registry addition is refused and the lock restored.
- Rust: stale refusal with the crate and edges from scripted `cargo metadata` output; registry guard (path-only kept, registry change restored and refused); change vectors.
- Membership (TS): two copies give byte-identical `Cargo.toml`, and a second run reports no members changed and leaves the inode, mtime and ctime unchanged.

## Test results (clone, crate-scoped, final run after the additions)

- **Rust**:
  - `cargo test --locked --offline -p semio-framework-repo-cargo-lock`: 23 passed, 0 failed. This includes the shared `locked_arguments` tests (policy vectors, change vectors, path-only vectors, refusal texts, `locked_program`), the scripted ensure corpus, stale refusal with edges, the registry guard, the cold-registry corpus and the real-cargo corpus.
  - The repo-cli crate still does not build in the clone (missing root `📜️script.ts`; release test file). The `lock_preparation` function was extracted verbatim from the edited hook and run with the real `locked_arguments` module against `lock-preparation.json`: 6/6 passed (`item7/rust-check`).
  - `semio-framework-repo-cargo-request` tests do not compile in the clone (`transaction_check` is missing, an existing condition).
- **TS (bun)**:
  - These all pass: refusal 5/5, cold-registry 1/1, lock module 17/18, registry-restore 2/2, immutable 1/1, membership 16/16, lock-refresh 5/5, refresh 1/1, remote-execution lock 3/3, funnel 5/5, owned capture 13/13, dependency commands 1/1, hermetic 15/15.
  - Locked-arguments 4/7 and spawn-sites 2/3: the remaining failures are only the Python step, and the TS assertions in those tests run before it and pass. The clone has no provisioned test Python, and the live interpreter hangs on start.
  - Cross-check with stdlib CPython 3.12 (`item7/oracle-check.ts`):
    - policy vectors 42, 0 mismatches;
    - path-only 13, 0 mismatches;
    - changes 8, 0 mismatches;
    - spawn sites: the Python oracle on the live tree finds 82 sites, equal to the inventory. During this run another agent pruned the clone: it removed `✏️s`, `🌎️hub` and `node_modules`. So the in-clone scan now sees only the `🧰️framework` sites. For the run I put a temporary `node_modules` symlink to the live install (read only) in `next-install/` and removed it afterwards.
  - The remaining lock-module failure is the clone's missing root `📋️project.json`.
  - Existing failures (also failing with the live originals): `🧪️testing/🎛️execution` budget test (timeout), native-build `🔐️custody`, the lock-closure churn-text test, `🗂️workspaces/🦀️cargo/🧪️tests/🟦️.ts` and `🌱️rust-host-lock-seed` (they need the runner's private repository and the root project.json).
- **Strict parse** (`node --experimental-vm-modules`, `stripTypeScriptTypes` transform mode plus `vm.SourceTextModule`, `item7/strict-parse.mjs`): all 24 changed or new TS files ok.
- No repository `Cargo.lock` in the clone was written by these runs. Every `cargo` call used `--locked`, and the real-cargo tests ran in temporary directories.

## Notes for the window

- `🧷️locked-arguments/🧬️schema/🔣️.json` is also read by the Rust lock crate, the request crate (`locked_arguments`) and `repo tools exec`. Any bin built from the new tree refuses stale locks immediately, so the lock keeper must run `repo dependencies lock --all` once (or `--scope <dir>` per Cargo workspace) after the manifests of the install land, before fleet builds start.
- The fixture `🛤️native/🔒️lock/🧪️tests/🧫️fixtures/🔣️.json` was re-serialized with indent 1 (same as before). Only the row "an immutable lock that lags is refused" changed.

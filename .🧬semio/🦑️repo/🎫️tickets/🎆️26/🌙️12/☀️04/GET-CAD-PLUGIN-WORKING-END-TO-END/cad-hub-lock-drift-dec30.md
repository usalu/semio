# Hub CAD lock drift after the media-ingress split

The live `🌎️hub/Cargo.lock` already contains the complete Hub CAD change. Use the live lock in the next coherent source cut. The old lock on `3a11debd95c5` predates the package split and must stay with that cut. The exact live lock SHA-256 at inspection was `0b13724fb7ace6365cd485e90e4374bb84cc50fb14c1560f5f9f9cd4974a2560`; the old lock was `d1100fc99ffef81bb9a939ca7e1c29d003416cdd1c5bca1967348f30e75b2be1`. The two Hub workspace manifests are byte-identical.

The lock closure walked all declared edges from `semio-hub-cad-component`, checking that each lock dependency resolves to exactly one package/version/source. It grew from 1,162 to 1,163 records. The only reachable changes are:

- `semio-plugin-decl-media` now depends directly on `semio-plugin-decl-media-ingress` and drops direct `semio-framework-hash`, `semio-framework-replication-command-ingress`, and `semio-framework-value-persistent` dependencies.
- The new `semio-plugin-decl-media-ingress` row records those three libraries, `semio-framework`, `semio-framework-job`, `semio-framework-value`, and the declared test dependency `serde_json`.

The lock-constrained filesystem walk resolved 990 local manifests in the old cut and 991 live. It found no missing or misidentified path dependency in either closure. The only changed local manifests were `🔌️plugin/📜️declaration/🎞️media/📦️packages/🦀️rust/Cargo.toml` and the newly added `🔌️plugin/📜️declaration/🎞️media/📥️original-media/📦️packages/🦀️rust/Cargo.toml` under the OS modules. The latter's library file exists and the manifest is an explicit root workspace member. The root workspace manifest additionally gained the WGPU picked-file routing and native extension store members, outside the Hub CAD component lock closure.

This was structural comparison of the locks and authored manifests. Cargo was not launched. No live lock correction was identified, and no files outside this note were edited. Receipts `20261230T030119530Z-65754-skhcgy` (lock graphs), `20261230T030152939Z-67781-vpa19m` (reachable manifests), `20261230T030207494Z-68644-3dspa5` (exact digests), and `20261230T030213968Z-69106-r75103` (root workspace changes).

## Frozen Hub fetch and the sibling cut

The next cut `2eafbf072fdf` froze the earlier `0b13724…` Hub lock and its managed guest stopped on `cargo fetch --locked` exit 101. The source-cut acquisition log had already said that its attempt to settle Hub offline was interrupted. The descriptor success did not prove the independently resolved guest workspace graph.

Managed read-only `cargo metadata --no-deps --locked --offline` verified that the frozen Hub workspace has 396 members, including CAD and excluding `semio-plugin-decl-media-ingress`. That ingress manifest belongs to the repository root workspace, which correctly retains its declared dev-only `serde_json` lock edge. Hub reaches it as an external path library and its correctly resolved lock drops that edge. The current live Hub manifest probe independently failed because its Norm members inherit an absent `workspace.dependencies.semio-hub-norm-din16798-editor` key. The light probe verifies membership and manifest parsing. It does not settle a lock, and the launcher only treats the closed `--no-deps` shape as light. No full fetch or compiler was started by this audit.

The retained descriptor sibling `6f6dad52138a` has the same Hub manifest SHA-256 `834bf7e5708da869172042b91e4bc1cacbd3c9d9d629f7c8bdce234b1a007ecb` and corrected Hub lock `cc121fcb41937f7dc2bfa4d8115b10cd136bc7a03a2b64b07cec3582bfcbe055`. Relative to the failed frozen lock, it drops only that dev edge and adds the Lowpoly transform's declared direct engine edge. The latter is outside CAD's 1,163-package lock closure but matters to a whole-Hub fetch. Both paired manifests are byte-identical across the failed cut, sibling, and live. The latest live Hub lock `560f820b5b421ceee3ecefd93f7997018695bf72c148279d45e2c88d28995c15` differs from the sibling only by two Acoustic rows outside CAD, accompanied by the new Hub Acoustic workspace member.

The sibling is not exact current CAD source. It preserves both previous CAD interaction and glTF hotfixes and the four extension locks, but uses SHA-256 `cdc2831cd21b9ade50bfadd8b38116e6b5b430349114fa1720bf8fcdf526f6ff` for CAD `📤️native-brep-pack/🦀️.rs`. The current live file and failed cut match at `77ce889231f41655c9c3bb6d11a017bc7e5df8049c1cf5cda04ff25428b2e753`. The sibling's duplicate/missing B-rep child refusal loses the live file's structured retained-effect and primary-failure accounting when demand was consumed. Use the corrected lock evidence when producing the next coherent cut and preserve the live authored refusal behavior.

Receipts `20261230T040138927Z-53630-91i76i` (managed metadata), `20261230T040156030Z-58331-mf8mzf` and `20261230T040217414Z-63479-nww3n5` (three locks and paired manifests), `20261230T040253870Z-72304-rw2dzj` (immutable row comparison), and `20261230T040300608Z-73977-sqjdsl` (native B-rep authored difference).

## Live Norm workspace declaration repair

The live Hub manifest probe failed before dependency resolution because `semio-hub-norm` inherited eight package keys that its Hub workspace did not declare. All eight wrapper packages already existed as named Hub members and declared that workspace as their owner. Restored precisely their eight canonical path declarations in `🌎️hub/Cargo.toml`, without changing member ownership or the root workspace.

The live Hub lock also omitted 14 already registered members of the Norm composition. Added their exact package rows from current authored dependencies, preserving every existing lock row, including the scoped ingress, Lowpoly and Acoustic changes. Every added dependency name resolved uniquely to an existing lock package or a member added in the same repair. This is path-package closure evidence without re-resolving registry dependencies.

The [neutral roster](production/fixtures/hub-norm-workspace.json) and [independent TOML check](production/check-hub-norm-workspace.py) failed before the patch in `20261230T040429621Z-95897-o0nadq` and passed all eight declarations and 14 lock rows in `20261230T040453056Z-1981-pk7wv1`. The real managed `repo cargo --store=shared --configuration=release -- metadata --format-version=1 --no-deps --locked --offline --manifest-path <live-Hub-Cargo.toml>` probe then exited zero with 411 members, including CAD, Norm and Acoustic, in `20261230T040505490Z-5275-b0mi36`. No full resolver, fetch, Rust compile or native build was launched in this repair.

Patch receipt `20261230T040452443Z-1983-4u48lo` pinned manifest SHA-256 `72e4e762133669b874a6ae12ca3d0ed3af9e80c257bfe36cec3f67ad04f307a0` and lock SHA-256 `680be688e8c6fa4d318473f8bdea565ae4e7c5537a85f5862b95434c8958446b`.

## Settled live Hub lock

Strict managed cut `2c8b3eb6bde3` retains the exact repaired live Hub manifest. Its resolver-settled lock differs from the earlier live lock in three existing local package rows only.

| Package | Settled dependency edges |
| --- | --- |
| `semio-os-infinite-directed-presentation` | Adds `semio-os-vcs`. Removes `semio-framework-graph-engine` and `semio-os-kernel`. |
| `semio-plugin-decl-views` | Adds `semio-plugin-window-transient`. |
| `semio-s-artifact-lowpoly-lowpoly-commands-paint` | Removes `semio-framework-tool-machine`. |

All three effects match the byte-identical frozen and live owning manifests. The wider immutable-ledger check found all 4,537 local Hub lock package names and confirmed identical matching live manifests. The lock package roster, registry rows, Norm repairs and all other prior rows were equal. The checked replacement atomically installed the exact frozen lock bytes after re-reading the live lock and workspace manifest. Live Hub lock SHA-256 is `554ba30880dbad56cfbcb797cb8d6b18bf9347277e1e38990f49907aa74430f7` and the manifest remains `72e4e762133669b874a6ae12ca3d0ed3af9e80c257bfe36cec3f67ad04f307a0`.

Receipts `20261230T041350428Z-32600-8vy86m` (exact row diff), `20261230T041359045Z-34866-2a6x04` (three owning manifests), `20261230T041418846Z-40041-r9eywz` (complete local manifest roster), `20261230T041442789Z-45805-lo0scj` (replacement), and `20261230T041443843Z-45804-wen71q` (Norm regression). No build ran as part of this reconciliation.

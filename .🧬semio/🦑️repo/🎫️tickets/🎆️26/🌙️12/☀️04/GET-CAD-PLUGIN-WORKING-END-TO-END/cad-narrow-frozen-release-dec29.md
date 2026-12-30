# Narrow frozen CAD extension release route

Use the registered development command from the live checkout root. The following requests Energy alone through the release compiler and publisher.

```sh
SEMIO_BUILD_MODE=release CARGO_BUILD_JOBS=1 repo dev browser-describe cad-extension-aec-building-energy
```

With no root operand the public adapter adds the internal `--snapshot-sources` option. The component owner prepares the selected component inputs, takes a fresh managed checkout snapshot with the selected workspace's Cargo lock settlement, holds the source while the compiler runs, and prints its exact root and digest. The public command accepts an existing owner-issued cut as `--snapshot-root "$CUT"` instead. The owner verifies the root, acquires checkout and Cargo registry custody for that cut, and skips live component-owner preparation. The registered command consumes ordinary repository dependencies and browser support prerequisites. It calls `ComponentsScript` directly under the original invocation, avoiding the native `repo components` dispatch through the global `workspace:components` Nx target. The usual compiler, dependency and capacity admission still applies.

A separate source-only command is available from the process module root if a cut must be issued first.

```sh
repo ./🏗️build/📸️checkout-snapshot/📜️script.ts capture --workspace=/Users/ueli/Documents/semio
```

The capture reports its managed root and digest and has no Cargo lock settlement step. Its process-lifetime holder ends when the command exits. Use the explicit retained-root command only after checking that the frozen workspace lock matches the intended pin. The registered component owner then establishes its own hold. For a fresh build with corrected locks, omitting the root is the narrower supported transaction.

Both browser-describe forms use descriptor write mode. A differing semantic pair may update the live component owner under the original invocation, even when the compiler reads an explicit retained cut. A byte-identical pair leaves its files untouched. There is no verify-only option in this direct command. The direct driver should be used with this behavior understood.

## Artifact and verification

For Energy the product-store model head is `browser/release/component-models/a63c8470c9e058857e93d0c9/head.json`. The current products partition path is `.cache/b/p/m`. The head names a 24-character immutable generation with raw WASI `📦️component.wasm`, `🧾️receipt.json`, `🧾️sources.json`, descriptor pack and descriptor JSON. The browser module is `browser/release/modules/🔥️cad-extension-aec-building-energy`, with browser byte receipt `browser/release/modules/.r/🔥️cad-extension-aec-building-energy/receipt.json`. Other CAD model directory keys are Core `43f7aeacc6bf1db2c4ec3e32`, Building `dcd4179066f8ccfc779a4e2b`, Structure `965a283803ead10751083d91`, and Shape `2662d790b02a65f490e6e534`.

Retain the command output naming its managed cut and digest, verify the intended frozen Cargo lock before accepting the component, and require successful driver completion. Record the model generation and verify the owner receipt's plugin identity, WIT package identity, release profile, target, raw byte length, streamed raw SHA-256 and component format. Check source evidence and the model receipt's `sourceTreeDigest` against the held cut. Verify the browser receipt's listed file bytes and hashes and require its `sourceTreeDigest` and `provenanceSha256` to equal the model receipt, plus the same plugin and release identity. The browser receipt may have a null `sourceCutDigest` because this path uses an ordinary verified checkout snapshot, distinct from the prepared-cut publication type. Keep the command's emitted cut witness. A pre-existing head or module directory is insufficient evidence of this invocation. These are native component-owner model and browser publications, with different schemas from the generic Cargo `--capture` file.

## Other native entries

`repo stage cargo` makes its own stage overlay, but only accepts stage flags before the first separator. It constructs `repo cargo --store=… --configuration=… -- <cargo args>`. Thus the user's `--capture` or `--hold` would be Cargo arguments, and the stage `--json` result is wrapper status, path and output lines. The top-level native `repo cargo` accepts both flags and its hooks can bind a genuine root-mode checkout snapshot receipt to compiler source. The build front's policy marks Cargo as root-mode and remaps manifests for its snapshot child. This audit did not establish that the currently installed native fast dispatch enters that front before taking a top-level Cargo request. The native `--source-root/--source-digest` option pair is bounded to the isolated retained-release/test contracts. Its release owner requires the selected Cargo workspace to be the snapshot root, excluding Energy's nested Cargo workspace. Do not rely on that option pair for this CAD extension.

Evidence from installed help and read receipts `20261229T180750118Z-47022-axx5zd`, `20261229T180845397Z-56805-717b30`, `20261229T181015108Z-92420-3i34w6`, `20261229T181022431Z-96130-az04ww`, `20261229T181045051Z-99299-n6vu2o`, `20261229T181059147Z-4885-78ppvo`, `20261229T181144713Z-23342-5rkl5u`, and `20261229T181155507Z-29028-bhwqbu`. No source cut, compiler workload or source change was initiated in this audit.

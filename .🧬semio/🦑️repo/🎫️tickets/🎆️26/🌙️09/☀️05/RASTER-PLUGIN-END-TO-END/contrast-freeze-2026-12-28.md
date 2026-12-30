# Contrast preview frozen candidate

Candidate source is `/Users/ueli/.l/raster/o/3f08/c/p`. It is a native macOS `cp -cR` clone of the relink-6 source excluding its root `.cache` and `node_modules`. The source has approximately 203,008 files and 2.00 GB logical content; clone blocks are shared until changed, while directories and file metadata consume additional space. Node's forced clone implementation returned `ENOSYS`; its incomplete destination was removed before the native clone.

The candidate changes only the pending UI refold guard in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`, admitting active gestures along with typing. The original file SHA-256 is `d1349ece9c17cc0a92dcb8435c4ffc016a98f5e7bf4a6f6f8c923495b46e9ab5`; candidate is `7b63822cbeb021ed29d6b4d05016a60a806155d5d4b26580eeef1827e9f2dd86`. Reversing that exact replacement yielded the original byte-for-byte; the original remained unchanged.

The current closure generator returned full-workspace fallback because its lock validation reported `semio-plugin-instance-close-maintenance -> semio-plugin-abi`. Therefore the existing relink-6 generated workspace was copied independently, its 46 absolute source links retargeted to the candidate, its mirror root updated, and transient holders omitted. `realpath` of the changed source through the workspace resolves into the candidate. With the pinned nightly toolchain and frozen Cargo home, `cargo metadata --offline --locked --format-version 1` succeeded with 1,289 packages and no package manifest under the relink-6 root. This is metadata validation, not a build or proof that the change fixes the browser gate.

After coordination, invoke the candidate build from the repository root with:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/contrast-frozen-relink.ts'
```

The driver uses an independent target/build directory `/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m/u/l/p-contrast-ui`, preserving relink-6 artifacts. It shares the existing Cargo home. No candidate build has been started.

## Relinked native candidate

The cold local package rebuild completed in 31 minutes 58 seconds in run `20261228T025253709Z-4453-sfs8sy`. It produced a 180,597,917-byte WASI component, SHA-256 `fc150698b50d2f8028be48c9249123acdc0e3926f5408c8e002e9a10798432ae`. The repository descriptor emitter compiled it, ran its descriptor and prepared the actor in `20261228T032516031Z-54150-15qed1`. Its browser component publication started in run `20261228T032606266Z-55489-7nvj84`.

The earlier centered-image crop regression remains red on relink-6. The native link and descriptor checks are prerequisites for repeating that regression on the relink-7 browser component.

## Incremental press refold candidate

The relink-7 packed trace showed a trusted non-committing `patchLayers` update followed by a commit of the same gesture only on Tab. The compositor kept contrast at zero until that commit, then published 0.25 and changed the center pixels. The press-ledger branch was absent from the first UI-page refold guard.

The live and frozen compilation sources now include live presses alongside typing and gesture lanes in that guard. The frozen edited file has SHA-256 `96dfd168f8ede83c155b8f4139ac567fd7f0660aeff8251e407dad8b46c89151`. Relink-8 reused the same absolute source path and began compiling the affected package chain in run `20261228T034844899Z-20681-co72my`. This remains a candidate until the focused input test passes while the field owns focus.

The private compiler volume reached 1.28 GiB free. A scoped cleanup retired 39 old wasm target units whose dependency manifests referred only to the relink-6 source and whose exact package and target had a relink-7 or relink-8 counterpart. Each removed unit was unlocked, and the old published components were retained. Free space rose to 2.75 GiB in run `20261228T035359286Z-27324-t8mlhi`.

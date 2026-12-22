# Shooting prototype descriptor drift

The active React build's captured source is `6f1ce20b35ec` at `/Users/ueli/.l/o/3f08/c/6f1ce20b35ec`. Its emitted descriptor warning records real drift: the German panel label changes from `Artefakt` to `Dokument`, and the beginning of the action list changes from `importSnapshotJson` to `setCamera`, followed by camera actions. The warning is capped to 40 canonical diff rows, so those rows are not a complete diff.

The committed semantic pair belongs to `🌎️hub/🧩️compositions/🎥️shooting/🧩️component/🔣️.json` and `🌎️hub/🧩️compositions/🎥️shooting/🧩️component/🛂️.descriptor.semio`. The source owner is the component crate under `🌎️hub/🧩️compositions/🎥️shooting/🧩️component/📦️packages/🦀️rust/Cargo.toml`.

The authored refresh route is `repo run workspace:components -- describe shooting --profile prototype`. The describe plan requires the actual Original workspace to match the checkout and its build mode to match `prototype`; the default facet is `model`. The command runs the selected component through the warm component driver with describe mode `write`, which publishes a differing pair to the owner. It does not promise to reuse a previously built component: Cargo and stage identity and custody determine reuse. No generator was invoked by this audit. Release mode uses shipped bytes; release `verify` refuses a mismatch, so the committed pair must match the released declaration when that path is exercised.

The current observed prototype model head is `.cache/b/p/m/browser/prototype/component-models/b84891a5a8031bba4c6fd7d9/head.json`, naming generation `a5c9ec6c42ed25c358c70d9c`. That generation contains `📦️component.wasm`, `🔣️.json`, `🛂️.descriptor.semio`, `🧾️receipt.json`, `🧾️sources.json` and `emitter.json`; the descriptor has `Dokument` and starts with `setCamera`, matching the active warning. Its receipt identifies the Shooting prototype and binds the component and semantic descriptor digests; the emitter record binds the descriptor and emitter identity. The physical generation is a product-store artifact, not a direct authorization to manually replace the committed pair.

Prototype component-driver mode is `local`: it stores the freshly emitted descriptor alongside its staged component and reports drift as a warning. Independently, the model publication retains and verifies the emitted pair, ties it to the actual linked component and source evidence, and publishes it as a product generation. The driver has continued beyond the warning into renderer-engine staging, so the advisory did not block the active stage. This does not establish that the browser is ready or that subsequent browser publication will succeed. Release `verify` is different and explicitly fails on mismatch.

## Regenerating from the warm prototype

The active ordinary model head has advanced to `ddad9c9895efe950ebbba62a`. The Wasm and decoded semantic descriptor pair both match the actual Shooting prototype receipt. The retained ledger has 20,575 source rows. Rehashing workspace paths found 13 differences from the captured build, all in the peer PNG manifests, the semio image snapshot crate, and the hub lockfile. No Shooting source changed in that comparison. The authored descriptor pair is absent from the model’s actual source ledger and is excluded explicitly from the component-owner freshness scan. The catalog still reads the authored pair as its own input.

From the repository root with the default cache, set an absolute writable ticket-generated output directory and run the registered describe target. The target supplies the required Original script invocation. Direct execution of the package script was refused because the registered parent was absent. Its ordinary dependency is the emitter build. The supported exclusion flag selects only describe, which verifies the warm emitter under normal artifact custody without requesting a Shooting compilation.

```sh
SEMIO_BUILD_MODE=prototype repo --language=en run \
  '@semio-tech/os-plugin-describe-rs:describe' --exclude-dependencies -- \
  "$PWD/.cache/b/p/m/browser/prototype/component-models/b84891a5a8031bba4c6fd7d9/ddad9c9895efe950ebbba62a/📦️component.wasm" \
  --out "$out"
```

The ordinary and pinned emitter publications both match the model’s binary, receipt and index SHA-256 values, respectively `6e17c59f134628da20271dd4425ce41da9e7efa16339a6143ea555402b7fd3a3`, `6ee20f3d852367aedce606cecf9b8044aa7b7a80aaa27536e5f49667e2d7df2d` and `25965a297e3471c78a9ea7c623bae1b266bb5d96d03f83a2249752748ec66d5d`. The standalone command selects the matching ordinary publication directly. Its native writer validates descriptor and guest identity before atomically writing both `🔣️.json` and `🛂️.descriptor.semio` into the output directory. This audit verified the provenance and command route without invoking the emitter or modifying the authored pair.

## Authored pair refreshed

The registered descriptor target succeeded under the alternate checkout namespace with `--exclude-dependencies`, using the actual published native emitter and the hash-verified `6c0e64acd9b8e5dc1ca26933` Shooting prototype model. The registry’s production decoder validated both forms. Its semantic digest `957c363f44b340591f7313e588993296834727b7c818d4596171bede894711d4` matches the model receipt, and both files exactly match the descriptor pair already emitted during managed guest staging. The repository’s `settleComponentDescriptorV1` in `write` mode updated the authored pair at the discovered owner after checking the original combined hash. A final byte comparison passed for both authored files. This is prototype evidence. The complete release profile was not built by this descriptor step.

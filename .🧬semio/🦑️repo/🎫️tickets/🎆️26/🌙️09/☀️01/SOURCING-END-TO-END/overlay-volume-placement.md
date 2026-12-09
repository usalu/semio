# Overlay Volume Placement

Live failure (Dec 8, 07:13): `repo ./📜️script.ts dev playground sourcing react prototype --source-cut` died with `RepoError: invalid dev.cut.source-overlay-must-share-the-source-volume`.

## Cause

Two independent derivations of the same short parent existed:

| Derivation | Used for | Volume aware |
| --- | --- | --- |
| `landOverlayBaseV1` (library, `build/land`) | scratch overlays, snapshot lanes `s/` | yes (peer added `~/.lv/o/<hash>`) |
| `checkoutShortParentV1` (process module, `checkout-snapshot/short-base`) | cut store `c/` | no (`~/.l/<hash>`) |

The peer's overlay volume (sparse APFS image at `~/.lv`, its own device) made only the first one volume aware. Cut store stayed on the root volume, overlays moved to `~/.lv`, so `clonefile` could never work and `withShortLandSourceOverlayV1` additionally demanded the live checkout on the same device, which can never hold for the volume.

## Placement rule (one base)

`checkoutShortParentV1` is the only derivation. Order: overlay volume (`<mount>/o/<4 hex of chosen + root>`), else the chosen directory (`SEMIO_LAND_CACHE/o/<hash>`), else the first of `~/.l`, `<checkout parent>/.l` on the checkout's device, else `~/.l`.

- cut store = `<base>/c`, lanes = `<base>/s`, overlays = `<base>/o-*`
- `landOverlayBaseV1` is now a thin delegate (`resolve(root)`), `snapshotBaseV1` and `checkoutSnapshotBaseV1` already derive from it / the same function
- capture from the live checkout into the cut store may cross volumes (`COPYFILE_FICLONE`, non forced: plain copy when not cloneable); cut to overlay is always one volume

To let the process module (lower layer) know the volume without a library import, the whole overlay volume module moved down:
`🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/` (module, policy, schema, python oracle, tests). Schema id is now `https://semio.tech/framework/process/build/checkout-snapshot/overlay-volume/v1`; the schema document index shards (`📚️library.json`, `🏃️process.json`) were updated by hand. The peer's design (image, markers, lock, mirror ports) is unchanged.

## Overlay admission

- `withShortLandSourceOverlayV1`: refuses only if the overlay base and the cut are not on one device (`sourceOverlayVolumeSharedV1`); the live checkout is no longer compared. The refusal text now names the cut (en/de).
- `sourceOverlayCloningV1(source, overlay)`: per actual source/overlay device pair, memoized by pair; another device pair is never cloning, otherwise a mandatory-clone probe in the overlay directory.

## Not done

Incremental capture (cloning unchanged files from the previous cut on the overlay volume when the live checkout is on another volume) is not implemented: capture still uses a plain copy across volumes, and an unchanged tree is still reused whole by the existing warm and digest reuse. Existing cuts under `~/.l/3f08` are disposable; nothing migrates them.

## Tests

- short-base fixtures gained a `volume` column and three volume cases (python oracle updated): cut store, lanes and overlay base share one base independent of the checkout device; chosen directory stays apart.
- real machine check: `checkoutSnapshotBaseV1(root) = <landOverlayBaseV1>/c`, `snapshotBaseV1(root) = <landOverlayBaseV1>/s`.
- short overlay: pair admission by injected devices, real cross-device refusal (`/dev` as cut) before anything is created, same-volume admission.
- land and volume suites follow the new `landOverlayBaseV1(root, environment, home, deviceOf, volumeOf)` signature.

## Files

- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts` (+ tests, fixture, oracle)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/**` (moved from `library/build/land/overlay/💽️volume`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts` and callers (stage-run, remote-worker, flow, remote-operation, fleet-collect, land tests)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short/🟦️.ts`, `🧪️tests/short.test.ts`, `🎛️commands/🛠️dev/📖️texts/🔣️.json`
- schema document index shards under `🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/`

## Results

(see final report)

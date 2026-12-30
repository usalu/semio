# DWG preview and Pages handoff

The staging script now supplies the preview publication receipt for the final Pages publication. The shared publisher compares the domain, release ID, paths, byte counts and SHA-256 digests before writing any file to the Pages checkout. This binds the checkout to the package prepared for the browser checks.

The focused fixture fetched an asset through the preview host and independently computed its receipt hash with Noble. A changed package was refused and the Pages checkout was untouched. Restoring the original asset allowed publication with the same receipt and bytes. Six assertions passed in `20261227T034453309Z-4714-5nolu4`. The fixture exercised the shared publisher with small unversioned assets.

The verification process uses a temporary loopback service. The finite launcher removes its private candidate after the proof exits. The `Packed DWG candidate` line identifies that temporary folder during verification. After successful staging, the existing repository command can serve the Pages checkout. The final argument requests a free port, which the command prints.

```sh
repo './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts' static-site serve '/Users/ueli/Documents/dwg.semio-tech.com' 0
```

The same command served an unchanged HTML fixture and shut down on interrupt in `20261227T034509848Z-6022-y7adeo`. No DWG candidate has been produced yet.

The browser proof now retains the reopened drawing surface as `reopened.png` next to the seed and edited DWG files. The verifier checks the PNG header and dimensions before reporting success. The missing-image regression reproduced the prior behavior in `20261227T034804774Z-20524-v8b79t` and passed after the change in `20261227T034820078Z-21980-0c7b9i`. The neutral image fixture was encoded and decoded independently with pngjs. The browser test type-check passed in `20261227T034842680Z-23782-oi5iat`. Actual Chromium capture still awaits the packed DWG origin.

The finite compiler now returns the managed directory path and the exact release inventory. The caller binds the inventory transport to SHA-256, and the managed `dev browser-pack-dwg` command opens the real release artifact under its held repository reader. It checks the completed inventory before and after pack. The Pages receipt then protects the preview-to-checkout step. [Current pack path audit](dwg-current-pack-path-preflight-20261228.md)

The retained-inventory reader enforces the same 8 MiB limit before reading and detects an input that grows past it. It rejects invalid UTF-8. An independent Bun digest verified exact retained bytes, including a UTF-8 BOM, in the focused run `20261228T030451393Z-14481-2uturb` with seven tests and 26 assertions.

Each native save-and-reopen case closes its editing context before launching the fresh Chromium context. The test checks that no previous context remains. This reduces simultaneous WASM and renderer residency while keeping the reopened session independent. The suite loaded with eight focused tests passing and seven origin-dependent cases skipped in `20261228T033030859Z-13122-zgvkwr`. Actual nested Cargo admission and Chromium memory usage remain unverified. [Nested capacity trace](dwg-preview-native-capacity-20261228.md)


The launcher now retains each successful producer inventory under a unique `🗑️generated/receipt-*/inventory.json` and prints its path. To retry packing and all verification gates for that retained payload, use `repo tools exec --light node -- <ticket>/build-and-stage-dwg.mjs <checkout> --resume <absolute inventory path>`. The native reader validates the current release-owner artifact against the receipt; a changed or removed publication fails closed. The digest is recomputed from the supplied receipt and is not an independent authentication of its origin, so use the receipt captured from the intended successful run. Retained receipts are temporary inputs and can be removed after the task. This affects future invocations, not the already-running launcher.

Resume receipt reads are bounded to 8 MiB, with an extra-byte check that rejects growth beyond the cap. Invalid UTF-8 is refused before the native digest and inventory gate.

# CAD Extension Core On-Demand Publication

## Integration

The official CAD static-site policy now declares `onDemandRoots: ["🧩️extension-modules"]`. The Site type and JSON schema accept a unique list of valid build-input root paths, and the static-site CLI forwards that property to `packStaticSite`. The packer retains those files in the release and marks split Wasm cores inside the declared roots with `load: "on-demand"`.

CAD `requiredFiles` now requires each of the four extension component cores, accepting raw `.core.wasm` or packed `.core.wasm.gz.bin` form. This verifies all four package inputs before packing; root admission then verifies the on-demand root contains a program core. The published application can retain the extension assets while its boot path chooses when to request them.

## Verification

The existing CAD Pages suite uses Ajv as an independent Site schema validator and `verifyStaticSiteInputs` as the publication admission validator. Its neutral fixture checks schema validity, rejects unsafe/duplicate on-demand roots, accepts raw or packed core alternatives, and refuses an extension when both alternatives are absent. A pack/publication test confirms the split extension Wasm receives `load: "on-demand"` and its part path is present in the dry-run receipt; a pack attempt without the declared root core is refused.

Command:

```text
repo tools exec --light bun -- test /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/cad-pages.test.ts
```

Result: 5 passed, 0 failed, 134 assertions (`20261228T044920306Z-81081-ekdx4x`). No Pages checkout or real candidate was staged or modified. The official command was not run end-to-end; its `packStaticSite` call visibly forwards the configured root, and the direct pack + publisher fixture exercises the same packed manifest and receipt contract. Concurrent `--verified-preview` support in the CLI was preserved.

## Source pins

- Site type: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts` — `920540a81007b44be83d1abbb80a8bf8a7267434babaf3b9760755d5de622c81`
- Site schema: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧬️schema/🔣️.json` — `89ba5d4ba8b37b4999a0eaaa2402d71173e4cd95c34639aea60e01fea0db3e18`
- CAD policy: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json` — `b0d576512a20a86fabc6ebd542bc5ed418434d6d4a979eaefda639646dae7d2c`
- CLI forwarding: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🏃️execution/🟦️.ts` — `5c97d777239d4881cfce1d08d9a0c818fc5818281b9fc6e7f6570a46b0e86426`
- CAD publication test: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/cad-pages.test.ts` — `043f7073d42484b1f28e091beb65924976748d84faabffbb64ea223b930a811f`
- Neutral fixture: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/🧫️fixtures/cad-pages.json` — `7ccf50aee7599083734e4dfa6477fb8f4843a3f6ac8c2edffedee79a6412ab12`

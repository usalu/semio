# BIM static release component compression

The existing `staticLocalStorage` declaration did not select compressed component delivery. The ordinary distribution Vite plugin only enabled that cooker for `SEMIO_STATIC_SITE=1`, which also affects unrelated Flow, Canvas, and output-layout decisions. The measured previous deployment decoded to 217,984,516 bytes from 35,313,342 gzip bytes (receipt `20261227T005318608Z-30863-nqmmpt`).

BIM's authored Vite config now supplies the existing site declaration to the shared Vite factory. The production component plugin enables its established gzip cooker for release profiles whose site declares `staticLocalStorage:true`; the existing explicit static-build selection is unchanged. Development serving and non-site variants retain their previous behavior. The established bounded streaming loader, compressed file naming and static part packer are reused.

Changed production paths:

- `✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🏗️builder/🌐️vite/🟦️.ts` imports and forwards its site declaration.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts` forwards the optional declaration to the production component plugin.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts` selects the cooker.

The release target already includes the variant contribution and its `ownerRoot/**/*` in its declared inputs; the site JSON lies inside that owner tree. Its explicit Vite import also puts it in the runtime source closure. No new graph target or ambient configuration is needed. The independent picomatch check confirms the declared owner glob covers that site path. An immutable source snapshot taken before these changes cannot establish that its output used this decision; inspect the actual produced module and component receipt, and recapture if that output or its task key predates the changes. Run16 captured `eba4ff028564` before this edit; real artifact verification is pending.

Focused schema-first vector and production-copier test passed 2/2 (receipt `20261227T005748553Z-47456-ckehim`): Ajv validates the real site and neutral vectors; fflate independently decompresses the emitted bytes and SHA-256 confirms identity; the existing loader rewrite is checked. Existing browser-core tests passed 5/5 (receipt `20261227T005701770Z-44254-ukkyyl`), including both generated loader forms, actual WebAssembly instantiation, and cancellation. The test vectors and schema are `site-core-compression-vectors.json` and `site-core-compression-schema.json`; the test is `site-core-compression.test.ts`.

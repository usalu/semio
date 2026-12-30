# Tender guest editor surfaces

The [mount probe](guest-mount.mjs) creates a fresh component and stages reactor calls through the framework's retained actor driver. It opens the Tendering, GAEB, ÖNORM and SIA editors in separate instances of that guest. It acknowledges each captured lifetime and each surface patch through reactor turns. The [JSON fixture](guest-mount.json) carries the same expected result to Node and Chrome. Ajv validated the expected empty bill against the Tendering artifact schema.

The probe uses the framework's Pack and scene decoders to read UI upserts. It checks the source window's empty bill and the text editor's Apply, Discard and `set-page` settings. It also checks the empty Positions table and the read-only Preview with zero net, VAT and total. Exact guest-issued patch receipts are used for acknowledgement. Tendering, GAEB and ÖNORM use EUR. SIA uses CHF.

## Results

The linked WebAssembly guest passed all 12 surface checks in Node 24.22.3 and Chrome 157.0.8103.79. Both matched the installed 601,553-byte descriptor Pack with 13 app entries. This run exercised the component WIT reactor and its decoded UI patches.

Run [the guest verifier](verify-tender-wasm.mjs) with Node's TypeScript transform, the linked component path and `--mount --browser`. Use `--reuse` once the verifier has transpiled that exact component. The component in this run had a largest core of 364,798,150 bytes, so it was tested directly through the native transpiler before the framework's release optimizer.

The [final buffered release](guest-open.md) also passed the twelve surface checks twice in Node and Chrome after name stripping. See [final core sizes and verification scope](tender-wasi.md).

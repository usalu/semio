# Paired House receipt

After the existing independent paired IFC/BCF oracle succeeds, the runner persists a pair-specific receipt with actual output filenames and SHA-256, source root and optional source cut, component Wasm SHA-256, raw compiler-provenance bytes SHA-256 and SHA-256 of `JSON.stringify` of the previously verified served receipt. Each export is streamed and hashed both before and after the oracle; a mismatch refuses the receipt. The served receipt and manifest are also rechecked after the oracle. The receipt is exclusive-create in the fresh run directory and represents only this paired oracle, not overall acceptance; an unrelated phase may still fail. A null cut explicitly records an existing unscoped invocation and does not establish a held cut.

Neutral test vectors were independently hashed with Python hashlib, and Ajv validates the receipt schema. Red run `20261211T004207073Z-87801-65w5zm` failed before implementation; combined runner/handoff run `20261211T004302373Z-88672-qctsm4` passed 27 tests including oracle failure, output mutation, receipt overwrite and cancellation. The before/after hashes detect lasting changes; they do not prove immutability against a transient change-and-restore while the external oracle reads. No actual browser output or corrected successor was produced.

## SHA-256

- `bim-acceptance-runner.mjs`: `70cc7b2f8ab5ba0e3d51bbd41f54e7ec6803b4d4d63808b477c676013b371057`
- `bim-acceptance-runner.test.mjs`: `6894bedacd8aef34752d38c46403cd258ead93582c0ef138c1d4e01d777fa6d6`
- `house-paired-receipt.schema.json`: `4bc1ab253da75e2bef8c7d277e36863476519c810a94d9e1b4b1c955d5728d29`
- `house-paired-receipt.vectors.json`: `b11ff148f69542cd88f07c49e15103fe5efea0f491eb9783a5034811dde09757`

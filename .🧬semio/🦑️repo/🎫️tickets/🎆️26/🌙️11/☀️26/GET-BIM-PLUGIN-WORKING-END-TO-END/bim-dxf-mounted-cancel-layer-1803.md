# Standalone mounted cancellation test layer

The optional Cargo-neutral review bim-dxf-mounted-cancel-layer-review.json is pinned at SHA-256 41a29256e104e631e835c1a4558750c912dba3fe3d4dc62e9abf0675530bfc67. It applies the mounted-test draft after the exact 1739 chain, without editing 1739 or the source orchestrator. It contains the modified test source and neutral fixture in the guest group and the fixture schema in the host group. These are closure group labels: the existing neutral-layer preparer requires both groups, and does not impose a path category on either group. No manifest or dependency input is selected.

Run 20261230T180237555Z-2196-8pn7pb checked the existing production review-schema validator and AJV, then independently selected rows with SQLite, verified object hashes, path uniqueness, protected dependency/path exclusions and traversal-negative examples, and checked preimages against the available 1739 staged chain. The three relative UTF-8 paths are at most 219 bytes. The independent check is bim-dxf-mounted-cancel-layer-check.mjs, SHA-256 c6b1d0bf32cfb20e3cbca0441fcd47d1d11ad9a1207042d8f1d2f7cbea399f1b. This does not open a sealed 1739 source, issue a native lock receipt, compile the test, or prove runtime cancellation.

After the 1739 candidate receipt exists and its physical bytes and SHA-256 are verified, the governed entry below can close and seal this separate layer. Replace <TICKET> with this ticket's absolute directory and <1739-RECEIPT-SHA256> with the verified receipt digest. The destination must be a fresh immediate child of 🗑️generated:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- '<TICKET>/bim-candidate-layer.ts' '<TICKET>/🗑️generated/bim-candidate-source-1739.json' '<1739-RECEIPT-SHA256>' '<TICKET>/bim-dxf-mounted-cancel-layer-review.json' '41a29256e104e631e835c1a4558750c912dba3fe3d4dc62e9abf0675530bfc67' '<TICKET>/🗑️generated/bim-candidate-source-dxf-cancel.json'
```

The entry validates the pinned parent receipt and review, the immutable parent snapshot, each path and preimage, and each content-addressed postimage; it requires neutral lock closure and emits a new candidate receipt. Its current script SHA-256 is ebc7d74b2f5a0cb78261dcd2e3baaa55dc7aa2ac6195a40904e5eda18f9443c4. Invoke only after the parent is actually published; any source drift or failed receipt check must remain a refusal. The next native test command and test limitations are in bim-dxf-mounted-cancel-1800.md.

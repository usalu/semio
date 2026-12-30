# Static site packer binds admitted source bytes

The fresh publisher run first failed while linking the live packer. It imported an absent source-admission module (`20261228T082805594Z-88046-nq5wz4`). [The recovery note](static-pack-source-owner-0831.md) records the exact authored owner recovered from g1-m01 and its verified SHA-256. The held canonical release capture predates this extraction. Its packer has no reference to the newly extracted file, so the active release cut was retained.

The restored source guard captures path and content digests. The packer now checks the digest of every input it actually reads, including HTML before rewriting, ordinary copied assets, and the raw bytes read by the streamed WASM splitter. Its final check still validates the source owner and full inventory.

The neutral fixture covers a correct owner, owner mismatch, missing and additional assets, a persistent change, and a temporary change restored after the script was read. The temporary change was accepted before the fix (`20261228T083110577Z-2476-91gqxg`). The pack, publisher, BIM, and XLSX suites now pass 67 tests with 98 assertions (`20261228T083127363Z-3152-qq0vm6`). The accepted site case independently checks the entry address through jsdom.

During these checks the managed release obtained its graph grants and began checking owners in the held capture. The native local build and separate fleet native test were still queued.

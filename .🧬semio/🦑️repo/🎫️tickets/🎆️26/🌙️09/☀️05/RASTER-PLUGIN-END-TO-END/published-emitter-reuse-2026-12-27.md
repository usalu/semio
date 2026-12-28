# Published emitter reuse

The explicit `--published-emitter <binary:receipt:index>` parser constructs a `DescriptorEmitterPinV1` under the actual mode. Its closed schema admits prototype only; the pinned reader additionally requires Original mode and platform to match. It cannot authorize the release build, even if its three digests are known. The separate release handoff is an issued attempt-bound capability, not a replayable CLI pin.

The old run `20261227T061231466Z-37537-b8utlx` reported its release descriptor-emitter prerequisite built and published at `.cache/b/p/m/browser/release/tools/descriptor-emitter/darwin`. A point-in-time unheld read found `semio-plugin-describe` SHA-256 `9a5d2caf48c6f6b7159c1d7ba58e1cc7686c5949040d68839c16d994d8a83431`, `compilation/receipt.json` `aa9f2c4e44b6fcbcd4288ae34d24f5bf2097e255b840bff42141e4a6f65332eb`, and `compilation/index.json` `335bae192078b902906eb1b62e1e814b6cb82e7f0e0165a0dfdd94d822534a30`. The index records release, old source dc90662909fd and lane qfa8e92. This read is not a scoped authentication or a claim that the later cut is current.

The ordinary release prerequisite already attempts safe reuse: `ensureFreshDescriptorEmitterV1` obtains the actual artifact reader, checks its complete compiler inventory, executable witness and cargo-home, and compares recorded source and Cargo inputs against the new source root. It accepts if fresh and otherwise builds under its normal singleton. Whether the newer cut is fresh was not tested. No build, source, artifact or job was changed in this audit.


## R10 exact frozen-source preflight, 28 December

The installed release emitter binary agrees with its retained executable witness `c13ad0ae73db2c0244185b50848e969c7c950b274edd8e708f5f2b4f794da8f1`. Its compilation index and receipt also agree. Source comparison against the exact R10 overlay in run `20261228T083739859Z-2654-uso8mx` found 2,546 matching source/wire/config rows and 15 differing Rust files. The differences include the verifier and the retained history call sites. The previous emitter receipt is therefore stale for the R10 overlay.

The isolated canonical target is `@semio-tech/os-plugin-describe-rs:release-tool`. It builds the descriptor tool independently of Raster and authorizes the source checkout from its invocation. A live invocation authorizes live, and the arbitrary overlaid P path cannot inherit an old checkout snapshot receipt. The prepared-cut emitter helper accepts prototype mode. The frozen release lane takes an issued, held snapshot with matching origin and digest. An emit from the existing tool is available as a local diagnostic, but the release update needs a fresh approved source snapshot and its actual release tool handoff. No additional unverified emitter was published.

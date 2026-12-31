# BIM native source handoff, 30 December 17:41 UTC

The live resolver, Cargo child and readback watcher are still present. The resolver is waiting at workspace 1 of 254, and the 17:41 host sample had −622 MB of memory headroom. There is no native lock group, accepted frozen report, assembled source or layered candidate. The real Pages descriptor still hashes to `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. Its complete dirty checkout was verified on the previous pass. [Pages baseline and release integrity](bim-release-integrity-1733.md).

## Native source handoff

The lock verifier atomically publishes an output-specific report. A rejected inventory goes to `bim-lock-verification-frozen-anw-pre-landing.pending.json`. The accepted path is `bim-lock-verification-frozen-anw-pre-landing.json`. Assembly requires the recomputed review digest and the verifier's recorded approval for any missing or extra locks. Reporting a digest for a rejected inventory cannot open assembly.

`bim-candidate-source-run.ts` takes the frozen receipt SHA-256, accepted report SHA-256 and exact review SHA-256. It checks the reviewed input bytes before staging, captures the base, applies the neutral Sheet layer and then the DXF Cargo layer. It resumes at the first missing receipt after checking each existing parent, report, review and follow-up chain. An orphan or changed layer stops the chain. It does not bootstrap the native compiler or publish to Pages.

The DXF follow-up is [review 1739](bim-dxf-cargo-layer-review-1739.json), 23 paths, SHA-256 `38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c`. Compose run `20261230T173858593Z-30997-b5gl8a` reconstructed the exact 1712 review, checked the replacement preimage and checked the two neutral fixture paths against the frozen tree. It verified all object bytes and parsed all reviewed source. The [dash allocation tests](bim-dxf-dash-noalloc-1737.md) cover the isolated behavior and the mounted vector method with model and retirement stubs. The new path avoids creating a temporary dash-run vector per DXF path. Its linear style scan and pending native verification are documented.

## Browser release gate

Full browser acceptance now requires the managed source origin and guarded compiler report and pin at argument parsing. The current 77-file authored suite digest is `d06bfcbdcb31b39faecc96005a1ef34847e3738de0363602b5a7f73fc74a3e95`, readback `20261230T173929446Z-32117-ddtro7`. The combined lock approval, source handoff, browser parsing and capsule suite run `20261230T174118359Z-36379-exh52x` passed 72 tests. The browser remains unrun on the real candidate. [Browser continuation and exact arguments](bim-browser-continuation-1736.md).

The private runtime binding fixture now checks strict projection and direct candidate ownership before and after the callback. Its test issuer is a deliberate standalone fixture. Real candidate provisioning requires the repository's planned-input read authority and exact first-party closure. [Runtime custody](bim-browser-runtime-custody.md).

## Subsequent verification

The frozen source check `20261230T174250544Z-40499-9yopaa` re-read all 2,962 reviewed entries and four managed lock bases. Read-only inspection of the live resolver's overlay reproduced 254 of 306 affected workspaces from 144 staged manifests. All four managed locks are in the selected workspace plan. The exact readback `🗑️generated/bim-native-lock-plan-readback-1744.json` has SHA-256 `914d8e83be51730d5b8a409d4d6e7bff963ceea321132628bf735393352f6b0d`. It identifies the allowed resolution scope for reviewing additions and omissions once the locks exist. It supplies no compiler verdict.

The [DXF native test audit](bim-dxf-1739-audit-1744.md) resolved every literal test include and parsed every changed Rust object in 1739. Run the native `semio-s-artifact-bim-model-sheets` tests once available. The readback also identified synchronous raw-buffer disposal and cold cancellation drops, so controlled physical retirement is still open.

The speed proof checks the browser's renderer identity against the authored hardware requirement. An attempted synthetic install stalled during a subprocess, and its disposable checkout was removed after cancellation. The installer Git check now runs asynchronously with cancellation. The repeat rehearsal `20261230T174738346Z-54348-z8mdqj` then passed and installed 10 of 10 synthetic entries. No real candidate images, latency values or upgrade results have been produced.

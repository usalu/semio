# Native I/O follow-up review

The active package importer resolves normalized sidecars into snapshot buffers and embeds images. The editor refuses export when buffers are missing or an image URI remains external; the self-contained exporter embeds resolved buffers. Existing independent package and export oracles cover these paths, but native tests remain unexecuted according to the existing reports.

The documented same-owner pick interleaving race remains an actual production gap. Its staged lifecycle contract is not advertised, and complete repair needs coordinated host admission, cancellation, terminal receipts, and editor activation. See [I/O workflows](io-workflows.md) and [WGPU pick review](wgpu-pick-review.md). No bounded independent repair was confirmed in this follow-up, and no source changes or tests were made.

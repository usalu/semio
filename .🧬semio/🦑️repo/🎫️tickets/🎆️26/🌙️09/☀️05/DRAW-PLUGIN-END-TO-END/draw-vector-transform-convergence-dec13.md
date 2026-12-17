# Vector Transform and Draw Candidate Convergence

The combined [staged candidate](🗑️generated/wgpu-mounted-draw-editor-and-raster-dec13.zip) has SHA-256 `292095158199d178aeb0249c0bb1492dd0e91ef30d31c3576109a9c3dcd66492`. It brings the retained Editor frame and gesture route together with the mounted raster and JPEG work. The single overlapping source retains the centralized Canvas frame validator and grouped painter from the raster stage. The validator and sparse patch semantics match the Editor stage. The editor rebase preserves the coordinator’s newer node-history test export.

The [coordinator replay](🗑️generated/wgpu-mounted-draw-editor-and-raster-dec13-final-dependencies-peer.zip) verified 286 source bases and 18 supplemental files at the `1797193173965-000000-g1-m03` snapshot after 1,100 journal events. No source was overwritten and all 53 divergent local files were preserved. Run `20261213T203808120Z-48094-ilggto` records the replay.

## Browser and native transform

The [overlapping-rectangle fixture](editor-vector-transform-workflow-dec13.json) starts with nested red and blue objects. Chromium drives physical pointer moves from [20, 20] through [45, 20] to [50, 20]. The actual retained Canvas host cleared the original position, painted the intermediate red edge, kept blue above red in the overlap, and returned to the original pixels on cancellation. It then painted the translated document following commit. Seven readback checkpoints matched the independent Sharp SVG rendering. The frame used one stable Layers digest throughout the previews and cancellation and changed the digest on commit.

The test fixture supplies its document and preview responses through the real addressed page receiver. An early harness version mistakenly recreated its observer component each publication. With a stable observer, the baseline passed the ordinary pointer sequence in `20261213T203845250Z-48633-cxqpve`. When the same logical owner receives a replacement action callback during preview, the baseline drops the active pointer lane and returns an unowned release with missing world coordinates, run `20261213T203953586Z-49809-fqd2r8`. The stage retains a dispatch object by window, controller and surface and updates the callback within that owner. The staged browser test preserved capture and delivered one cancelled release and one ordinary release with their exact world coordinates, run `20261213T203953595Z-49810-z6pv0f`. [Browser fixture](run-editor-vector-transform-browser-dec13.ts)

A hash-verified Chromium receipt replayed through the real native gesture handler in `20261213T203957357Z-49935-owntt5`. The first gesture emitted no mutation. The second emitted one move with matrix `[1,0,0,1,30,0]`, preserved lower-then-upper order and selected the upper object in the committed overlap query. During an active drag the gesture owner samples its captured grab, and the hover query runs at rest. The synthetic direct query during preview sees authored geometry. The browser test and the native replay use separate executions, with no live mounted guest callback between them. [Native replay and full receipt hashes](editor-native-overlap-move-dec13.md)

## Renderer and JPEG verification

The centered archive’s exact centralized renderer parser passed five complete frame fixtures, 13 shared sparse fixtures and one exact native-emitted frame in `20261213T203605971Z-46192-gou4wz`. The fixture covers the retained frame parser and scoped host inputs, with full renderer linkage still open.

Odd encoded 4:2:2 and 4:4:0 JPEGs matched Sharp byte for byte both with and without restart markers. Broken restart sequences produced reconciled content failures and retired their owners. [Encoded sampling and restart results](jpeg-encoded-axes-dec13.md)

The local capacity broker reports normal memory pressure and zero free bytes inside the managed Rust image. A source-matched runtime build, full GPU presentation, and a real browser gesture driving the mounted guest in the same execution remain unverified. The combined archive has not been applied to the live replica.

# Corrected media and archive observations

On source-current `c47ba98e` served at 6075, large PNG and JPEG both failed before a layer or paint. PNG worker at 18:47:33.125 UTC reported guest linear memory 513,605,632 of 536,870,912 bytes; at 18:47:46.288 it reported `member.publication: operation output exhausted`. JPEG worker at 18:48:06.316 reported allocation of 96 bytes failed, followed by a Wasm unreachable trap. Both host operations report aggregate transfer and retirement failure. The exact reports are `🗑️generated/performance-dec10/fresh-paged-canvas-corrected-png-en/report.json` and `...jpeg-en/report.json`.

Independent attached repeat passed: 48-layer import in 8,987 ms, PDF export, then 192-layer import in 2,695 ms. Archive op103 temporarily reported 131/139, then reached 1651/1651 and was acknowledged; op187 reached 1759/1759 and was acknowledged. It did not reproduce a sustained stall.

Corrected base test stopped before second SVG because healthy `draw-pdf` progress messages were counted as errors while diagnostics were enabled. The ticket-only trace overlay was updated afterward to exclude only the measured `^draw-pdf (?:stage=|calls=)` progress forms; its syntax and matching were checked. Base recorded a transient wait at 18:48:34.842–35.722 UTC, archive op116 AwaitingMembers and replacement op768 Initializing, admission `(fault-page-or-seal, source)`, local grant one item, pending true, then op116 completed and was acknowledged at 18:48:36.322.

The later Demo raster workload aborted with Bun 1.4.2 main-thread segmentation fault, status 139; it is separate from the guest memory failures. No extra browser or compiler was launched by this monitor.

The downloaded `mixed-raster.svg` independently rendered with Sharp at 200×200: 3 paths, one XLink image, 4,112 orange pixels and 2,304 exact opaque imported-color pixels `(22,211,167,255)`. The downloaded 13,054-byte PDF has a 48×48 RGB Image XObject containing 2,304 copies of `(22,211,167)` and an associated 48×48 grayscale SMask containing 2,304 copies of 255. This verifies payload and alpha, not PDF renderer compositing.

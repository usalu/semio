# Paint2d frame projection reuse

The Raster Paint2d surface previously called `paint2dFrameV1(scene.documentSyncJson)` twice during normal non-navigator `syncAll` (fit decision and stored frame). That routine parses the entire document JSON. `syncAll` is also refreshed for camera, hover, selection and brush changes which need not change the document, so a large unchanged layer forest was repeatedly parsed during interaction. This establishes repeated work, not a measured latency.

Live `🖌️Paint2dHost/🖼️canvas-fit/🟦️.ts` now exposes a one-entry frame reader scoped to one surface. `🖌️Paint2dHost/🟦️.tsx` uses that reader for the fit decision and frame update; it recomputes when the exact document string changes, caches null results, and retains the existing fit law. It does not share state across documents or windows, cache a history, or change scene authority.

The language-neutral `🖼️canvas-fit/🧪️tests/cache.json` drives repeated unchanged, changed, malformed, and returned-to-old inputs. The instrumented real reader checks parse-call counts and compares projection/transition results with the unmodified parser; SQLite independently checks JSON layer counts. The test was red before the reader existed (20261228T140048181Z-93885-9r1cx5) and passed 1 test / 32 assertions (20261228T140114854Z-94586-o0yhnl). The existing five fit-transition cases passed (20261228T140125614Z-94825-ea40wi) with the ticket-local `paint-fit.vitest.ts` config.

No browser performance measurement or mounted full-surface test was run, so no elapsed-time or memory saving is claimed. No B/Pages file, heavy build or browser was touched.

The reviewed cache and Paint2d fit-call hunks were mirrored into the frozen successor. Its isolated frame cache test passed 32 assertions in 20261228T140341040Z-97846-3bbyof. A Bun-only microbenchmark of a synthetic 512-layer, 75,629-character document compared the exact projection routines and checked identical output. Repeating the old pair of parses for 500 updates took 125.689 to 127.326 ms. The cached reader took an average of 0.138 ms per 500 updates including the initial parse in the aggregate (20261228T140422488Z-98857-gdwpfq). This measures the projection only; it is not a browser frame-time or startup benchmark.

The final combined mounted selection, Delete routing and image-content run passed all 158 cases in the frozen tree (20261228T140756325Z-4192-scacur) and the live tree (20261228T140828087Z-4855-2ov6tr).

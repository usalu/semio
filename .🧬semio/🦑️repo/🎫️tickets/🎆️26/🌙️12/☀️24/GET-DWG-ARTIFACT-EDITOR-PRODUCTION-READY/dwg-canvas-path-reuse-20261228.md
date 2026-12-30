# Retaining Canvas2d paths across DWG camera repaints

The actual Canvas2d painter reconstructs a `Path2D` for every nonempty scene or clip path on every repaint. A direct probe of the shared painter called it twice on one segment array and observed two constructions and identical SVG. The renderer already has a `canvas.frame` counter in `JsonLayersCanvasSession.renderFrame`, `canvas.path` beside construction, and `scene.page.read` in the scene reader. They are host counters available after a harness installs `globalThis.__semioCounters` in the owning realm. They do not measure frame duration or decoded DWG object count. Confirm that the packed origin uses these host paths before interpreting zero counts.

The held overlay binds a weak path lookup to the parsed canvas picture. Camera repaints reuse the same decoded records. New parsed pictures start new lookups, and detaching releases the parsed picture. Direct callers retain the ordinary mutable-input behavior. The cache passes through viewport anchoring and the original-image paint route, and indexes clip and scene geometry by segment-array identity rather than record ID or content string. Host colors and camera transforms remain canvas context decisions. The lookup is not used by an app or window with a different parsed picture.

The current candidate test ran seven cases and 26 assertions in `20261228T135321401Z-14959-x9o2yb`. The neutral fixture's SQLite oracle independently generated the reference SVG commands. The tests covered pose changes using replacement content, identical geometry in separate arrays, null paths, distinct parsed-scene lookup scopes, current direct mutable callers, and two anchored repaints through the actual drawing method. The duplicate red probe saw the direct behavior pass and a missing retained path reader on the unmodified source.

| Synthetic layers | Direct median | Retained median | Direct constructions, six repaints | Retained constructions, six repaints |
|---:|---:|---:|---:|---:|
| 1,000 | 1.102 ms | 0.235 ms | 6,000 | 0 |
| 10,000 | 6.654 ms | 1.724 ms | 60,000 | 0 |

These are six alternating Bun samples per mode from `20261228T135352737Z-16085-5j49u5`. Each synthetic layer has 20 segments. The first cache pass constructed all 1,000 or 10,000 paths. The harness stubs Canvas and Path2D, so these results measure the JavaScript painter and SVG string construction only. Browser rasterization, retained native path memory, first drawing paint, large DWG throughput, and interaction latency remain unmeasured.

The overlay, fixture, test, and benchmark are ticket-local. Neither live renderer file was edited. Before landing, verify all parsed-record consumers treat geometry as immutable, run the focused renderer checks, and compare actual frame/path counters and memory on the browser-proven DWG origin. A packed shell not using this renderer does not exercise the optimization.

## Shared record ownership finding

The subsequent alias test failed the proposed cache in run `20261228T135840090Z-26060-rxgvyu`. The real scene-record cache returns shared nested objects. Mutating a segment through another reader makes the direct painter show the new endpoint while the proposed retained path keeps the old endpoint. The fixture restores the mutated value. The manifest-picture route can also publish caller-owned arrays, so simply freezing all ingested geometry would change that API. The candidate stays held until the content owner can supply an immutable geometry representation on the actual rendering path. A full per-frame or per-overlay clone would discard the existing chunk reuse and add synchronous work to large drawings.

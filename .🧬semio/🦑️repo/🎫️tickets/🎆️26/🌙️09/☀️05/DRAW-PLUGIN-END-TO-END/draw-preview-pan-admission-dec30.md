# Draw image previews after panning

A pan could leave all four preview decodes working on the previous viewport. The canvas now yields one offscreen slot when the new viewport has queued images and no visible decode is active. The interrupted source stays queued for background loading, and its late completion cannot publish or change the active count. Frames with unchanged image priority do not reschedule the queue.

The regression holds four decodes at the first viewport, pans to a fifth picture, and shows that it starts immediately, paints first, and leaves room for the interrupted source to resume. It reproduced the stall in `20261230T160926988Z-57032-hdsaeq`. All 65 Canvas2d tests and 343 assertions passed in `20261230T160954898Z-65076-v5pyl2`, and all 16 mounted startup and image tests passed in `20261230T160954898Z-65077-feqirl`.

The managed Rust scene test obtained a Cargo lane and fetched all 100 missing locked dependencies. It is now waiting for compiler admission under host memory pressure. At 16:10 UTC both release producers and their staging, browser, and Pages promotion watchers were still live. The Pages manifest still identifies the installed preview. The repository cleaner remained active at the last observation.

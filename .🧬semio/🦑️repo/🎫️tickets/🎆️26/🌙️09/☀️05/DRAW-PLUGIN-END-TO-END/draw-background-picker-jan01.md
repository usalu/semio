# Draw background pattern picker

The picker now records thumbnail requests for the exact published visual. It verifies the asset ordinal and identity before displaying a result. The request fits in a fixed-size bitmap and does not read image pixels. A single isolated, paid job per visual samples the requested images into 48px previews, incrementally produces PNG data URIs, and publishes completed entries into the scene lifetime. Requests made after a scene has settled use the existing pending-effects route. A thumbnail-only reconciliation takes no additional store snapshot. The properties panel re-renders as each preview becomes available.

The native render path now passes the existing paged URI to an accessible image builder, without assembling a contiguous URI or a PNG inside the inspector. The earlier thread-local thumbnail PNG cache and per-render base64 cache were replaced by scene-owned entries. The catalogue holds a completed image for each requested ordinal until its scene retires. Worst-case storage is bounded by the scene's asset limit and the 48px URI limit. Retired entries and partial jobs follow the original controlled close path. Native memory and timing across a fully scrolled large picker still need runtime measurement.

Baseline snapping indexing now checks whether its job owns the exact visible scene. A raster detail candidate can be installed without stopping that baseline's indexing. The mounted regression exercises the two roles concurrently. A separate mounted test covers duplicate thumbnail requests, progressive properties refresh, the no-snapshot-read route, and paid close. The independent worker test covers neutral source pixels, PNG decoding by the existing third-party test library, short grants, and cancellation during sampling and encoding.

The thumbnail sampler and worker now live in a focused native leaf crate. Candidate raster publication and snapping index data preparation moved under canvas-output, which keeps the mounted scene compile unit within the repository limits. The existing mounted candidates API still refers to the same implementation. The release source policy covers the new ownership paths, moved sources, and paged carrier.

| Check | Result | Receipt |
| --- | --- | --- |
| Shared TypeScript thumbnail fixture | Three cases passed | `20270101T071803639Z-42924-45w7zr` |
| Draw workspace limits | Zero overages after moving the raster publisher and snapping index | `20270101T073951820Z-24548-zziffz` |
| Draw native grammar audit | 22 sources checked, no new grammar diagnostics | `20270101T074208821Z-11320-ib2hxu` |
| Release source policy | Six checks passed | `20270101T073951826Z-24547-l2gw6o` |
| Locked workspace metadata, no dependency resolution | 60 workspace packages including the thumbnail leaf | `20270101T074228275Z-37483-vjy5oz` |

Native mounted tests were submitted as managed request `929`, and the thumbnail leaf test was submitted separately. Native type checking, native execution of the grant assertions, and the signed English and German browser journey remain pending. The native worker and paged builder have independent [worker](draw-funded-thumbnail-worker-jan01.md) and [UI carrier](paged-image-source-builder.md) notes. The [runtime scheduling audit](mounted-preview-job-scheduling.md) distinguishes normal surface render scheduling from the legacy retry. The [picker review](picker-jobs-review.md) identified request starvation and premature progress loss, addressed by the fixed view-interest mailbox, cancellation check, and stopping a job turn after each ready thumbnail.

All five release processes were live at 07:42 UTC (`20270101T074208818Z-11321-8j835g`). Native and Vite remained queued for local capacity, and staging, signed acceptance, and Pages promotion remained chained to them. The Pages checkout still contains the prior preview. No commit or push was performed.

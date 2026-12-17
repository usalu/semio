# Draw Retained Scene Handoff and Private Raster Admission

The mounted UI frame now has a staged owner for private scene effects. The effects can survive multiple widget paint turns, quote the work required for preflight, and seal before the frame's draw append. The owner hands off the effects only after that append completes and before the mounted hit-registry update. Stale frames, append faults, and surface closure retire one funded unit at a time. An underfunded close disables handoff immediately and retains the original payload for retry.

The separate raster admission change moves producer generation binding after successful insertion into the private prepared input. An absent raster page owner, stale generation, exhausted item credit or denied slot insertion now leaves the rejected producer's generation untouched. The production frame transaction branch uses the same helper and retains the original rejection retirement route.

| Guarded candidate | Paths | SHA-256 |
| --- | --- | --- |
| [Mounted scene frame](🗑️generated/wgpu-retained-scene-frame-dec13.zip) | Seven, including the scene host contract, mounted owner, retirement and inherited group scissor. | `484ec618b1e560f6e57b997ca442242ced32679d99833ac85922bda228a92488` |
| [Private raster input admission](🗑️generated/wgpu-frame-raster-admission-dec13.zip) | Three, including raster producer generation checks, prepared input, and the mounted frame transaction. | `874c2caab203174044700e590c8af6c7f2ac77bfc961b0e0ae7c5376ff6c8bdb` |

## Verification

- All ten staged Rust files passed the pinned nightly parser. Three native tests compiled and ran the exact effect owner and raster admission methods with allocation and producer fixtures. SQLite 3.50.4 independently checked 13 effect ownership transitions and nine raster admission cases. Tests cover typed ownership mismatch, rejected duplicate installs, underfunded retirement, early and repeated handoff, missing pages, inconsistent generation, and admission refusal without mutation. Run `20261213T031340083Z-94003-lvg17s`. Harness SHA-256 `69e1a6480e3ac2a84d5e251397c2ce4115513bdfa25bee6f0af955ff3cfa5876`.
- All ten staged bases matched the [coordinator capture](🗑️generated/wgpu-scene-frame-and-raster-peer-dec13.zip) through 114,856 replayed journal events. No scoped path differed locally. No shared source or signed artifact was overwritten.
- The [stepped Canvas painter](wgpu-group-scene-stepped-effects-dec13.md) advances one scope operation per call and stages scene hits and framing intents. The [raster batch work](pending-raster-batch-dec13.md) verifies private producer preparation and an atomic validated queue append for one surface. Grouped mounted rendering can use the existing private prepared-input path instead of queueing global requests during paint.

## Remaining integration

The Canvas host still needs to install a typed scene payload and hand it into the enclosing `AppFrameBuild` owner. The [production owner audit](canvas-paint-owner-route.md) distinguishes the mounted UI handoff from final presenter acceptance. Private raster producers must reach `after_chrome.resource_input` in the frame transaction. Hit and framing effects must travel with the enclosing frame until the presenter accepts its witness, with fallible checks completed before that commit. Canvas identity and camera mounting currently mutate global state in the original host route and must move behind the grouped-frame acceptance path. The guarded stages do not activate that path.

The linked build, real decoder and GPU runs, and signed guest remain unverified. The [build recheck](draw-build-recheck-0302-dec13.md) found no ready worker, a remote HTTP 401 and a 13.41 GB host disk shortfall. No build submission, worker restart or cache deletion was run.

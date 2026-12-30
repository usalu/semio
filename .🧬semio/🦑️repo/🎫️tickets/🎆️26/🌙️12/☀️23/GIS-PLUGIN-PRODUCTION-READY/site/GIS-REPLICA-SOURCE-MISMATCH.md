# GIS replica source mismatch

On December 28 at 21:23 UTC, the hub and g1-m15 returned the exact local Terrain overlay manifest and glTF package source through the read-only fleet mesh. The overlay manifest SHA-256 begins `577babde1ef0`. The repaired glTF package begins `5d7d90815748`. Runs `20261228T212354209Z-79541-gq4lna` and `20261228T212502341Z-82183-e80lmn`.

| Path | Local SHA-256 prefix | Committed shared SHA-256 prefix | Shared bytes |
| --- | --- | --- | ---: |
| `📋️build-owners.json` | `92c50f3ebbd2` | `50888251456f` | 2,702,278 |
| `🌎️hub/Cargo.lock` | `9fef4f6eb798` | `867ae6b1158d` | 2,979,672 |
| Terrain `Cargo.lock` | `cb38cb7cab98` | `063c1491cc8f` | 617,471 |

The newer shared hashes come from committed journal events. The hub and g1-m15 listing sizes agree. Each read of shared bytes rechecked the complete digest. The current shared lock rows for Terrain Overlay carry `semio-framework-dsl-record` in both scopes. Comparing the pre-change Hub lock and local losing version found exactly that semantic change. The newer Hub lock already preserves it. Runs `20261228T212650334Z-86818-hpjt0h`, `20261228T212708945Z-87539-91ckkv` and `20261228T212727469Z-88284-ekna4x`.

Local status reported ready and converged. The g1-m10 cut had already consumed 102,314 bytes of segment 33, past the owners entry at 76,379 and Terrain lock at 83,406. The g1-m16 cut had consumed 1,493,012 bytes of segment 25, past the Hub lock entry at 1,455,181. Runs `20261228T212327363Z-78578-5yuyja`, `20261228T213034788Z-96223-0emjse` and `20261228T213045749Z-96663-o5zslu`. The status expresses the replica's saved progress and queue, which can differ from worktree bytes. The persisted cursors are retained on ordinary restart. The documented CLI has no verified scoped replay path. The whole-tree verification was stopped after roughly 30 seconds.

The owners addition registers the glTF KTX2 crate. Its registration set also changed two glTF manifests. The new path dependency is absent locally and the authenticated store has its manifest and implementation. Several lockfiles arrived in a separate set. Selective installation of the owners file would introduce further inconsistency. [KTX2 closure audit](KTX2-SHARED-REGISTRATION-AUDIT.md)

Repository blocker `g1-m07-976` now records the requester-side divergence. The local release was already queued before these checks. At about 21:29 UTC the earlier protected release acquired capacity. The GIS startup reservation was still waiting for available memory and the other catalog request. The independent Pages checkout awaits a completed fresh browser candidate.

# Retry Accepted Canvas Camera Dispatch

The [guarded scene-state candidate](🗑️generated/wgpu-canvas-accepted-camera-dispatch-dec13.zip) adds `dispatch_accepted_canvas_camera_step`. The caller supplies the original platform acceptance timestamp and the turn grant. The step checks the current camera owner and framing revision, then queues the deadline through the original bounded camera directory. A held scene or directory borrow returns pending. A storage refusal retains the dispatch intent for retry. An already newer deadline for the same owner satisfies the intent without extending its wait. Replacement or retirement of the exact accepted scene supersedes the older intent.

The caller must keep both the update and the original acceptance timestamp across presenter turns. The step runs outside the checked GPU acceptance callback, where scene state is already borrowed. The caller still owns the returned old controller and must retire it under a grant. The ordinary camera route retains its original scheduling behavior.

## Validation

- Two native tests ran the staged dispatch methods with the actual camera directory implementation and simulated scene ownership and cells. They checked underfunded admission, newer deadlines, stale ownership and framing, and a busy-directory retry with the exact packed allocation receipt. SQLite 3.50.4 independently matched seven fixture cases. The three staged Rust paths passed the parser. Run `20261213T035651885Z-32561-h6g9r4`. Harness SHA-256 `e6f97ba498aa0318acdcbb0b6ee21248e4ff995461aa010e8517c1538d53ff58`.
- The [coordinator comparison](🗑️generated/wgpu-canvas-accepted-camera-dispatch-dec13-peer.zip) replayed 125,266 events. All three local and coordinator bases matched. Stage SHA-256 `bae85034f937d380bdea99faab02d414c5562f96ffabe17c71ad98ff9e433f3a`.

The typed Canvas payload and post-acceptance presenter caller are still pending. Native source-matched linkage, browser execution and GPU presentation remain unverified. The 03:57 UTC storage sample had 1,115,521,024 free bytes against the 14,495,514,624-byte floor and the remote fleet endpoint still returned HTTP 401. I kept the candidate private to the ticket.

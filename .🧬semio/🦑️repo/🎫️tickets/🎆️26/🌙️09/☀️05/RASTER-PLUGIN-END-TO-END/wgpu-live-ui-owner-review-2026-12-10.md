# WGPU Live UI Owner Review

The exact 26dc80aabadd renderer shutdown reported 90 occupied UI value pages and 68 occupied collection slots, with zero queued value roots and no pending value handbacks. The failure is therefore not explained by the returned-value queue.

The retained UI engine is a Worker-owned global containing the per-window UiSurfaceRegistry and its trees. Frame shutdown retired the host, paired engine surfaces, snapshot and mailbox, but did not call the retained UI document close protocol. Existing window closure captures the exact surface token and generation, queues it, and advances its close under the original caller until the engine removes the terminal surface.

The Worker shutdown now uses that existing protocol to retire every surface in its per-Worker engine before handing off host retirement. It drains already queued window owners first, then admits one exact registered surface per paid turn. It does not remove a surface without the existing token/generation and terminal checks. A neutral two-surface JSON fixture and Rust regression cover a prequeued surface and a second registered surface.

The native regression and managed cfg-aware source-boundary gate have not run. A literal non-test path scan estimated UI-engine at 8 files / 166544 bytes, browser-worker at 2 / 76247, and host-winit at 8 / 148561; this estimate is not a gate verdict. The two newly declared internal Cargo dependencies require managed lock verification.

The final review moved retained-grant validation ahead of the SurfaceId clone, while a borrowed check lets an empty engine finish without extra byte credit. The window-queue predicate alone excludes detached work: `close_ui_document_one` also advances retiring focus/clipboard work and the detached scene owner. The worker close now invokes that pump even when the window queue is empty, and reports terminal only when the pump advances no such work, the queue is empty, and no registered surfaces remain. No heavy verification was run.

# WGPU scoped group Chromium integration

Chromium ran the actual frame Worker source in a test-only source harness alongside the real page-side WGPU Hub discovery authority. The harness mounts two actual prepared and published WGPU plugin handles using synthetic descriptor and catalogue fixtures. The Worker’s production host-io request and cancellation are transported through a small fixture bridge to the real host grant route.

A deliberately held host catalogue check was cancelled: both owners remained resident and published. A fresh exact two-owner grant then retired both in one batch; both owner disposers stayed held while the host accepted another discovery, and the same Worker realm answered a later status request. The final run passed at 20261227T140650081Z-7091-gj3u2p. Inputs are wgpu-scoped-chromium-proof.ts, wgpu-scoped-chromium-worker.ts and wgpu-scoped-chromium-host.ts.

This validates the production Worker retirement and host authority in a browser using test ingress and fixture transport. It does not boot the renderer, invoke a guest actor, or exercise the production page transport. No product ingress was added and no managed build was started.

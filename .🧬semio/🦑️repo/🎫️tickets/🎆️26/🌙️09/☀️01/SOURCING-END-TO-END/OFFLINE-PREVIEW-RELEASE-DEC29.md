# Offline preview acceptance

The full Pages journey now opens the real curated stock record after a service-worker-controlled offline reload, in English and German on desktop, phone and tablet. It uses the existing real selection and painted canvas check, and records the post-reload preview timing and raster fingerprint. The receipt is refused when any profile lacks that evidence. The GPU-unavailable and existing prototype proof profiles retain their own scopes.

The staging fixture reproduced acceptance without an offline preview, then passed all three rejection cases for missing pixels, an unusable raster and invalid timing. All 32 Pages fixture tests passed. The exact candidate has yet to render this journey in Chromium, so no offline rendering or speed verdict is claimed.

# Flatten browser timeout: import offer

The relink 5 full-gate log shows that the Flatten Image scenario timed out in `waitForImport` before dispatching Flatten. Its captured notice explicitly offered to import the 4,000 × 3,000 image at 2,364 × 1,773; the existing gate did not accept it. Merge Down uses the same setup.

The release browser gate now clicks the exact offered size before awaiting the imported image. The existing pixel-count assertion still requires a layer of at least four million pixels. This change corrects the acceptance workflow; it does not establish that Flatten or Merge Down passes. A focused browser run against the rebuilt bundle remains necessary.

A focused local run against the retained relink-5 proof accepted the offer and exported a 512 × 512 composite from layers 512 × 512, 2,364 × 1,773, and 700 × 700. After the Flatten command, Chromium closed while the gate awaited a single image. The log does not establish why. A simultaneous compiler and memory contention prevent treating that closure as a product failure; Merge was stopped when it began to avoid further contention. Neither edit is verified.

The gate now lazily opens the separate archive/export browser so focused page scenarios use one Chromium instance at a time; it also stops its memory sampler on failure. Bun successfully parsed the modified gate. Repeat both scenarios when capacity permits.

The completed runner log identifies the closure: the repository host memory warden cancelled Chromium root PID 36645 at 3,850 MB, exceeding its 3,604 MB headless-browser cap. The warden attributes a subject its own memory plus descendants whose nearest subject is that subject; this is a Chromium-root process-tree footprint, not a per-renderer or per-worker measurement. The log does not give a process breakdown. The faster view PNG in `check` is intended to reduce encoding time and has no demonstrated peak-memory saving. Shared-image and transfer-list changes described in the import-speed audit were in `second` and were not established in relink 5.

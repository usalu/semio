# First-visit GIS cache warming

The Pages assembly previously issued its complete offline warmup after eight seconds. The GIS Wasm core alone is 33.2 MB compressed. On a slow connection, the timer could issue a second fetch while the worker still downloads the same core, particularly when the main request began before the service worker took control.

The app page now warms the descriptor during boot and waits for the existing boot-progress element to leave the page before requesting the rest. When service worker registration completes after boot, it requests the full set immediately. Controlled requests keep their ordinary service worker caching, and the explicit warmup still uses the HTTP cache for resources that had already loaded. No third-party library was added to the runtime.

Both JSDOM regressions reproduced the timer behavior and passed with the boot-state change. All five assembly tests passed. The staged build passed the existing channel 27 HTTP smoke over three routes and 19 assets. Only the two editor HTML files differ from the previously verified 1,231-file release. Full import, cached boot and offline reopen are queued for Chromium before copying the two changes into the real Pages checkout.


The Chromium check was cancelled before it started so its queued reservation would not delay component compilation. The staging candidate also shows bilingual guidance and a landing link if JavaScript is disabled. The assembly suite covers both editor routes, and all nine tests pass. The real Pages directory retains the previously verified build until the staged browser behavior can be checked.

Chromium passed the map check on the portable staging candidate at 21:00 UTC. The check imported a local map, waited for the service worker to cache 64 assets including the descriptor and compressed GIS engine, disabled browser networking and reopened the saved map. Local cold readiness was 2,018 ms and offline reopen took 1,416 ms, each measured once in a fresh test profile. The equivalent terrain test is queued.

Chromium passed the corresponding terrain check at 21:20 UTC. It cached 64 assets, reopened the imported terrain with browser networking disabled, and recorded 1,599 ms cold readiness and 1,088 ms offline reopen. Both tested editor HTML files were then published into the Pages checkout. The 1,231 deployed files match the tested candidate byte for byte. The checkout passed the three-route and 19-asset HTTP smoke test.

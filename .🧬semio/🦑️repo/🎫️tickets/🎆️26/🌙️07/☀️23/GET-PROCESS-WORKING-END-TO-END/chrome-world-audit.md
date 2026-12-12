# World Replay in Google Chrome

The existing World vector still uses WebDriver U+E012 and U+E014 for the Sun sliders. The Chrome runner translates them to Playwright ArrowLeft and ArrowRight and retains the vector's existing Mod behavior. The shared vector retains its historical Firefox behavior.

For Chrome, step D1f requires a drop in the event set that D0 populated exclusively from trusted browser events. The runner bypasses the Firefox synthetic branch and records the native transport and trusted event kinds. Step D2 still checks the exact reordered timeline. A dragstart, dragover, or dragend alone fails the Chrome run.

The language-neutral fixtures cover the two arrows, modifier and named keys, a trusted drop, incomplete drag, and empty evidence. The test compares the arrow mapping to the installed Playwright WebDriver translator. The focused run passed 4 tests and 24 assertions, and strict scoped TypeScript passed. A live World run is pending the required fresh publication and primary Chrome cases. No browser launched for this change.

Run after the primary Chrome gate on the HMR-disabled canonical preview. Set `HUB_RECEIPT` to the actual verified Process receipt.

```sh
SEMIO_LANGUAGE=en PROCESS_ACTION_PRELOAD=1 PROCESS_URL=http://127.0.0.1:6022/ \
  HUB_RECEIPT="<actual-process-receipt>" SCENARIO=process-actions-world.json \
  TAG=d1206-fresh-chrome-world repo tools exec --light bun -- "<ticket>/verify-process-chrome.ts"
```

The current World vector contains 86 steps with 81.7 seconds of explicit settling. Allow roughly two to five minutes after the preview is ready, including mounted app startup, screenshots, and browser polling.

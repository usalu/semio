# Image-tool persistence

The image tool could paint several pictures while persisting only the first. Switching tools immediately after choosing a file reproduced the loss: three WebP blocks painted, but only one survived reload. Waiting for each import before switching persisted all three. The failing trace showed `setActiveUtility` rejected a stale immutable document root, followed by `inkApplyEvents` timing out awaiting completion.

Utility activation forwarded to the guest outside the per-instance document edit queue. It now shares that queue with document edits, holding its turn through any typed-operation completion. Local utility selection still updates immediately; queued work checks its owner before forwarding and keeps represented refusal paths.

On the rebuilt 6082 prototype, both immediate and delayed tool-switch probes persisted three of three WebPs after reload. The full Chromium photo journey passed 48/48 with zero faults: JPEG, PNG, GIF, WebP and a 5.3 MB photo all persisted five of five after reload through each of drop, paste and image tool. Every image import reported no notice. The browser probe uses IndexedDB archive digest changes and reload as independent persistence observations.

The focused queue regression covers an edit followed by utility activation and utility activation followed by an edit. The repository test-file dry run did not return after more than a minute and was cancelled; this unit test has not yet been executed.

## Replacement ownership during image preparation

The open file chooser and asynchronous decoder now keep the starting image key and revalidate the current mounted photo before preparation and before the existing atomic asset/block update. An intervening lock, deletion or different image key refuses that replacement and presents a localized notice. The four neutral lock/change by chooser/decode combinations reproduced preparation or obsolete document events in 20261228T065552495Z-24356-ok6h87. All 204 mounted cases passed in 20261228T065635992Z-32929-bpnqay, including the previous valid chooser route and its document-retirement regression. The independent AJV and lodash oracle passed in 20261228T065710379Z-40221-rochjl. This is mounted source evidence, with no exact release or native file chooser claim.

A native chooser's image filter is advisory. A prepared plain-text file previously emitted both asset and image replacement events in 20261228T070043372Z-87439-zqg39p. The image replacement commit now requires a prepared image media type and reports the existing file-read notice for other types. The full mounted run passed all 209 cases in 20261228T070105510Z-92189-teh4t9.

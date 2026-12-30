# Cold startup network interruption

`network-interruption.py` serves the installed Pages checkout on loopback. Once the browser observes positive, incomplete program-download progress, the test endpoint shuts down active packed Shooting core response sockets, records each response path and its sent and total bytes, and rejects new packed-part requests for two seconds. It requires a partially sent `semio_hub_shooting_component.core.wasm.gz.00[012]` response to have been cut. It then accepts either automatic decoded-preview recovery or an actionable in-app Try again followed by decoded-preview recovery, checks browser exceptions and attempted external requests, and does not reload the page. The server sees worker-originated traffic independently of page-level browser network instrumentation.

Command from the semio workspace:

```sh
repo capacity run --memory=1150 -- repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/network-interruption.py' '/Users/ueli/Documents/3d-to-2d.semio-tech.com' '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
```

Run `20261229T162530874Z-15765-cs6641` was admitted but stopped before navigation because the bundled Playwright Chromium was absent. The command above uses the installed Chrome from the previous acceptance runs. The revised command passed as run `20261229T162809979Z-23009-u77qcm`. The installed package receipt previously checked by the primary task is `59aa7f7be7e5d336b5c1509e097d3b08180ca6b65e2af4e3069d27f7a7729802`.

## Observations

At 5,634 ms the UI showed “Preparing the program” and 0.1 MB of 22.9 MB downloaded. At 5,701 ms the loopback server cut all three active packed core responses: `.000` at 393,216 of 8,388,608 bytes, `.001` at 327,680 of 8,388,608 bytes, and `.002` at 393,216 of 6,136,069 bytes. During the two-second outage the server denied six renewed part requests with HTTP 503. The app recovered automatically, without a reload or a retry click: by 21,081 ms the menu and canvas were visible and the preview decoded to 256 × 256 pixels. No uncaught browser errors or attempted off-origin requests were recorded. The result is a local loopback interruption, not a measurement of a remote network.

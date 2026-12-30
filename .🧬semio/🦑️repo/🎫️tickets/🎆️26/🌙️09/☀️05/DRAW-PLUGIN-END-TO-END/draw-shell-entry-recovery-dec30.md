# Recovery when a generated editor shell cannot load its entry

The generated HTML now listens for a load failure on its marked boot module. It provides a localized alert and a Reload button before application code is available. The listener ignores unrelated stylesheet and image errors and removes itself after the marked module loads or fails. The small handler is in the HTML, so it is available when the module cannot be fetched. This fault path does not alter the current URL.

- Three localized recovery cases failed because the generated page had no fault UI in `20261230T040207826Z-27987-ywhvp4`. Full release-generation suites passed 19/19 in `20261230T040245704Z-48087-q8kcsv`.
- The Vite-backed controlled fixture executes the inline handler from generated `index.html` and `404.html` in JSDOM, dispatches the module error, and confirms preservation of the nested pathname. Staging, digest-pinned promotion, installed-byte verification and the packaged worker probe then passed in `20261230T040330811Z-72665-o8y710`.
- The independent release verifier now requires the root base and noindex on the 404 page. Its neutral checks cover a nested route without redirecting it and verify that relative install assets resolve against the root. The installed prior preview lacks the base. [404 release verification](draw-404-release-gate-dec30.md)
- Draw's text editor clears the remembered vertical caret column when Home or End changes it. The mounted text-overlay suite passed 18/18 with independent nearest-stop checks. [Text navigation verification](draw-text-line-goal-dec30.md)

The shell tests dispatch DOM events in JSDOM. They do not prove a real browser's network failure or CDN cache behavior. Exact native and frontend producers and Chromium validation remain live in host admission. The Pages folder still holds the previous preview.

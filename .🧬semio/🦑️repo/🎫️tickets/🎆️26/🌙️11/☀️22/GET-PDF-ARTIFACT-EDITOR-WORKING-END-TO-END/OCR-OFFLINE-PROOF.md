# Offline recognizer proof

The runnable proof is prepared, but recognition has **not** run. A 512 MB / one-core request through `repo capacity run` remained queued: admission reported 5,449 MB short while rel5 and its native growth grant were reserved. The queued request was cancelled to leave the build undisturbed. Startup time, recognition time, maximum memory and recognition accuracy are therefore not yet measured.

`ocr-offline-cases.json` supplies English “Hello world 2026” and German “Über Größe 42”. `ocr-offline-fixture.py` uses MuPDF to rasterize each page at 3× and creates independent expected word boxes. Both 1200×360 PNGs and their expected geometry were generated successfully. `ocr-offline-adapter.cjs` parses successfully and defines an owned raster-in / words-out shape. It will check exact word order and Unicode, finite bounded rectangles, confidence, and overlap and containment against MuPDF’s independently generated word boxes. This is a Node worker proof, not browser integration or a complete OCR feature.

The local installation in `🗑️generated/ocr-proof` contains Tesseract.js 6.0.1 and Tesseract.js-core 6.1.2; its `bun.lock` pins the transitive packages. The worker and core are loaded by explicit local paths, the trained data by a local directory, with gzip and cache disabled. No network is needed for initialization or recognition once assets are present. macOS `sandbox-exec` denies all networking to the process and descendants; a separate localhost connection probe returned EPERM. The sandbox is a local diagnostic, not the cross-platform runtime contract.

Both fast models are pinned to tessdata_fast commit `87416418657359cb625c412a48b6e1d6d41c29bd`. Model SHA-256 values:

- `eng.traineddata`: `7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2`.
- `deu.traineddata`: `19d219bbb6672c869d20a9636c6816a81eb9a71796cb93ebe0cb1530e2cdb22d`.

Licences are retained at `🗑️generated/ocr-proof/LICENSE` (model Apache 2.0), `🗑️generated/ocr-proof/node_modules/tesseract.js/LICENSE.md`, and `🗑️generated/ocr-proof/node_modules/tesseract.js-core/LICENSE`. Model URLs, sizes and checksums are recorded in `🗑️generated/ocr-proof/assets.json`.

Once capacity is free, run from the repository root with this ticket directory substituted for `TICKET` (the model and installed packages must still be present):

```sh
repo capacity run --memory=512 --cpu=1 -- /usr/bin/sandbox-exec -p '(version 1) (allow default) (deny network*)' /Users/ueli/.local/share/semio/node/v24.22.3/bin/node "$TICKET/ocr-offline-adapter.cjs" "$TICKET/🗑️generated/ocr-proof"
```

Successful recognition writes startup and total timing, peak sampled RSS, and validated word output to `🗑️generated/ocr-proof/result.json`. The current fixture was generated using the already existing ticket-local MuPDF oracle virtual environment. The production tree and runtime dependencies were not changed.

The network-denied recognizer proof completed successfully once the rel5 link released capacity. It returned `Hello world 2026` and `Über Größe 42` in the expected local word boxes. Total runner time was 282.672 ms and peak RSS was 135,626,752 bytes. This measured the two synthetic local images and the ticket-only Node adapter. It did not mount OCR in the editor or test PDF mutation, undo, or Save.

The standalone browser-worker proof also passed in actual Chromium under the repository capacity grant. It requested only same-origin local worker, core and selected-language assets, recognized the English and German words in the independent MuPDF boxes, and cancelled both immediately during initialization and during an active recognition. The page reported no script error or nonlocal request. The generated run was `ocr-browser-r1`. The editor still needs the raster revision binding, native invisible text transaction, searchable view, undo and Save integration.

# Sourcing proof of concept

The retained prototype was served on December 27 at 03:27 UTC at [the local Sourcing preview](http://127.0.0.1:53265/). The verified copy is under `🗑️generated/proof-of-concept` in this ticket. Its 377 files were copied from the retained prototype and checked against the source bytes. The browser test recaptured the artifact before and after the test to confirm matching bytes.

Playwright Chromium verified startup, all ten extension receipts and WebAssembly modules, keyboard and touch curation, a rendered 3D preview, and persistence after reload in English and German. The first stock row appeared after 11.035 s and 12.080 s on desktop and 11.979 s and 9.894 s on the touch viewport. The machine was running a native release compilation concurrently. The receipts are `🗑️generated/proof-desktop.json` and `🗑️generated/proof-mobile.json`.

The first mobile test hit the drag handle inside the container matched by the stock-name locator. Browser event tracing identified the target. The test now hit-tests the rendered name and dispatches a touch tap on the visible text. Both mobile journeys passed with that correction.

The ten catalogue filter journeys also passed on desktop in English and German using the exact retained prototype and the authored rich demo picks.

The proof uses the December 24 prototype profile. Current-source release verification, offline operation, and Pages deployment remain open. The Pages checkout retained its original contents.

## Rendered preview checks repeated at 05:18 UTC

The immutable prototype remained the same 377-file publication at 226,999,424 bytes. A stricter Playwright gate decoded screenshots of the rendered canvas, measured dimensions and quantized colors, and recorded a SHA-256 per locale. Real Chromium desktop and touch contexts passed in English and German. Desktop canvas captured 600×366 CSS pixels and 115 colors in both locales. First stock rows were observed at 13,730 ms and 11,113 ms on desktop, and 11,007 ms and 10,895 ms on touch. Proof receipts are `proof-painted-desktop.json` and `proof-painted-mobile.json` under the ticket’s generated directory.

## Tablet verification at 05:55 UTC

Chromium passed the touch journey at 834×1194 in both languages. The preview yielded 95 and 91 quantized colors on a 278×388 raster. First stock rows appeared in 13.073 s and 10.498 s. Warm reload persisted the curation in 11.635 s and 12.507 s. The exact receipt is `🗑️generated/proof-painted-tablet.json`. This was a local online prototype run.

## Startup timing with native compilation active

The later desktop run recorded response headers, body completion, transfer size and main-thread long tasks. The dominant compressed Wasm body contained 50,042,761 transmitted bytes and finished at 2.995 s and 1.637 s. The first rows appeared at 18.932 s and 17.227 s. Chrome reported four main-thread long tasks in each locale, totaling 450 ms and 384 ms. A stock increment and visible curated row took 1.585 s and 1.282 s. Selection through painted preview took 3.494 s and 2.277 s, including the browser screenshot assertion. This measures the gap after transport on the retained prototype under host contention. It leaves worker compilation, instantiation and application readiness timings to be measured on the exact current release. The receipt is `🗑️generated/proof-timing-desktop.json`.

## Worker timing follow-up

One retained prototype run with observation isolated to the served worker response measured main-core streaming compilation complete at 1.117 s, actor ready at 1.146 s, and the first visible stock row at 12.958 s. The last observed UI patch arrived at 12.933 s. A second run showed message and more-work turns continuing after actor readiness before the final visible-surface acknowledgment. These are local observations of the retained build and identify application work after instantiation as the main startup interval worth profiling.

The bounded worker trace reconstructed 123 distinct `setContributions` calls as ordered 8,192-byte pages. Nine complete typology definitions of approximately 80–131 KB passed independent SHA-256 verification. The capped capture also included part of a tenth definition. The current source publishes one command argument set per contribution pack instead of the prototype’s page sequence. This source difference requires a fresh release timing to quantify it.

## 3D interaction rerun

A sequential en-US and de-DE Chromium rerun passed on desktop, phone and tablet. Each case selected stock, checked the painted canvas, moved the real camera with pointer or touch input, confirmed the camera position changed, and verified the curated stock after reload. The camera distance changed by 13.393 viewport units on desktop, 12.219 on phone and 16.111 on tablet in both languages. These checks used the authenticated prototype on a transient loopback origin.

The production Pages smoke now records camera movement separately from first-paint timing. Staging requires painted and interactive previews in both languages for all three devices as well as the existing offline and byte-inventory gates. The synthetic staging test passed, including refusal of a native receipt with no camera movement. The real Pages checkout was untouched.

At 12:30 UTC on 27 December the authenticated prototype passed desktop keyboard curation undo and redo for Glulam GL24h in English and BSH GL24h in German. The same journey is required by the current Pages acceptance and staging receipt.

## Portable document round trip at 12:55 UTC

Chromium exported a 27,206-byte Sourcing archive, undid the originating curation, and imported the downloaded archive to restore the quantity in both languages. It refused a malformed archive with the localized unreadable-file notice and retained the document and its quantity. German logged one nonfatal archive-loader fallback during the valid import. The exact browser receipt is at `🗑️generated/proof-archive/proof-portable-archive.json`.

Deadline check at 2026-12-27T12:59:42.903Z confirmed HTTP 200 and byte-for-byte equality with the authenticated proof entry. The Pages checkout still contains its original domain and repository metadata.

## Catalogue restocking after the deadline

At 13:54 UTC the same retained browser artifact opened a fresh example context, removed the example, and showed an empty Pool. Keyboard activation of the visible Restock control returned 20 visible stock rows with unique identities in both English and German. The first restored row arrived in 2.906 s and 2.889 s respectively. This is a prototype measurement, separate from the current release.

## 14:22 UTC property editing

The retained prototype passed the same identification property change in English and German. It changed Product standard from EN 14080 to EN 14081-1, retained the edit after a 3.5 second background-save allowance and reload, and returned the field to its localized unknown value on reset. The typology defines the options but no default for that property. EN 14080 is the seeded stock value. An immediate reload before the background save settled originally recovered the old value. The current source already includes a pending-write page-leave guard. Its behavior still needs mounted verification on the release artifact. The evidence is in `🗑️generated/journey/proof-details.json`.

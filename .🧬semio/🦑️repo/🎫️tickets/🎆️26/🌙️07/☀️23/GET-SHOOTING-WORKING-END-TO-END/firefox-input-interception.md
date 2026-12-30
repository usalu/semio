# Firefox app-input integration smoke

Run the delivered static site with `SEMIO_FIREFOX_INTERCEPT_PICKER=1 repo tools exec --light python -- <ticket>/run-firefox-bidi-import.py <site>` under a normal 1150 MB `repo capacity run` grant. The ticket harness starts stock Firefox headlessly and serves the supplied site on loopback.

The test temporarily wraps `HTMLInputElement.prototype.click` for the first file input created by the application, restores the original method, and attaches that same input hidden so BiDi can obtain its shared reference. It suppresses the native picker for this input and selects the real Forest fixture with Firefox's `input.setFiles`. It requires one change and no cancel, the exact fixture size and SHA-256 on the buffer read by the application, and a visible asset plus a changed decoded drawing preview. The observer records the application's own read; it does not replace the input listener or modify product files.

This verifies the app's file-input integration with a BiDi-selected file. It does not exercise an operating-system file dialog or prove that a person can complete that dialog. The existing native-picker mode remains separate.

The focused harness fixture suite passed all four tests. On 2026-12-29, stock headless Firefox passed the full smoke against the delivered `/Users/ueli/Documents/3d-to-2d.semio-tech.com` static site under a 1150 MB grant, including the exact-byte read, one change without cancel, visible Forest asset and changed decoded preview. The first run failed to find an input after the first click; the passing run used the bounded click retry.

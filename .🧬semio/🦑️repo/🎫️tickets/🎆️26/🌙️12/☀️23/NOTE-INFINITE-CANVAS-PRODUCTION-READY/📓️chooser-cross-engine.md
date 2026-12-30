# Controlled chooser cross-engine evidence

The existing source-host `🧪️chooser-browser.{html,tsx,mjs}` was run sequentially through ticket-only `🧪️chooser-engines.mjs`, which adapts the launch engine in a disposable generated copy and verifies exact adapter anchors. The original probe was not edited. Its script SHA-256 was `08a18f1262ca2b20c41cf77826380be7cbb1eab10e6b529b0df229b672df4783` in both runs. The shared renderer sources were not pinned between engines.

- WebKit run `20261228T105622043Z-77414-yp01uz` exited 0 with all assertions and no page errors.
- Firefox run `20261228T105657430Z-79131-v70uo8` passed all browser assertions with no page errors but exited 1 because macOS ACLs blocked removal of the disposable test home. The exact home `🗑️generated/chooser-firefox-zviWQo` was subsequently removed through repo-managed Python and an empty system ACL, run `20261228T105727952Z-80351-2nuk1e`. This is a browser-assertion pass and separate cleanup, not a clean command exit.

Both engines observed a genuine Playwright filechooser after keyboard Enter on the mounted current-source Insert menu (the harness programmatically focuses its Insert button and uses End). The chooser was multiple; Playwright supplied one four-byte binary and one UTF-8 text file. The current Ink host emitted two correctly ordered `importContent` action envelopes with exact binary data URL, text, file names and 24-unit placement cascade. Neither engine reported a page error.

The fixture mounts the source InkCanvasHost with a controlled projected document and records its actions; it does not run the Note guest, persist/reopen a document, qualify a release candidate, validate a native OS picker cancellation, or prove keyboard traversal to the initial Insert button. Supplying files through Playwright does not operate a native file dialog. No formal gate or product file was changed, and no Cargo build or release browser candidate ran.

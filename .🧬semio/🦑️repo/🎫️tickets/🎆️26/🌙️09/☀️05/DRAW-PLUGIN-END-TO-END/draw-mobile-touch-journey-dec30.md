# Pinned mobile touch journey

The opt-in mobileTouch journey uses a 430 × 932 touch-enabled Chromium context. It creates a coloured reference, records its exported layers, and sends two contacts through Chromium CDP Input.dispatchTouchEvent on the visible canvas. It requires two distinct trusted touch pointer downs, at least a 15% increase in reference width in actual canvas screenshots, and unchanged exported layers. An endpoint hit-test refuses a canvas obscured by UI. Native touch delivery, mobile layout, and this whole journey remain unverified against a staged release. No single-finger drawing acceptance is claimed.

The shared runner only runs this case when explicitly selected and requires a release version, manifest SHA-256, and blank start. With an admitted served release and Chromium, invoke from the workspace root with the actual pins and ticket output path:

```sh
SEMIO_TICKET_DIR='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated' repo tools exec --light node -- '✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs' --serve '<staged-release-base-url>/' --locale en --output '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/mobile-touch' --journey mobileTouch --blank-start --release-version '<release-version-sha256>' --manifest-sha256 '<manifest-sha256>'
```

The language-neutral touch plan fixture and independent SQLite count oracle passed 1/1, eight assertions (20261230T070320753Z-16840-i3jeb7). Node syntax checks passed for the plan, journey, and runner; current runner and journey checks are 20261230T070348729Z-58865-38lcai and 20261230T070348729Z-58864-l26q0v. These verify planning and syntax only. TouchEnd uses an empty point list as required by the locally installed Chromium protocol definition.

## Single-finger follow-up

After the verified pinch conditions in the authored journey, a separately hit-tested CDP contact now drags the Rectangle tool beyond the host's eight-pixel touch slop. The journey requires one trusted down and an up, exactly one new non-degenerate rectangle, an unchanged reference layer, and one undo restoring the baseline. This is authored acceptance, not a result from a browser; neither pinch nor follow-up has yet been run against the pinned production release. The exact invocation above is unchanged.

The language-neutral drag fixture adds fixed coordinate and contact-count expectations checked independently with SQLite. The planning tests passed 2/2 with 14 assertions (20261230T070834993Z-87111-83ofzs). The updated plan and journey passed Node syntax checks (20261230T070908202Z-38122-ce7mfi and 20261230T070908202Z-38123-ul6zhl).

## Interrupted long press after reload

The active signed `mobileTouch` journey now moves to the selection tool after the reload proof, hit-tests a visible canvas point, and starts a touch before a focus interruption with no terminal pointer event. It then starts a distinct contact, delivers the retired contact's late release, and requires zero stale menu dispatches and one new dispatch. It cancels the last contact on exit. The test captures the menu event at the window to avoid changing selection through menu actions, and the same journey verifies the recovered document layers afterward. The event schedule uses DOM PointerEvents and a window blur event. Earlier pinch and drag steps still use trusted Chromium CDP contacts.

`test-draw-interrupted-touch-chrome.mjs` bundled the actual helper into Chrome and exercised the same journey function against both the pre-fix listener set and current code. Before the fix it observed one stale and one total menu. The current helper produced zero stale menus and one total (`20270101T095423166Z-91355-r7hbn8`). The existing seven fixture and persistence tests and all six acceptance-runner tests passed. The full signed mobile run still requires the pending release candidate.

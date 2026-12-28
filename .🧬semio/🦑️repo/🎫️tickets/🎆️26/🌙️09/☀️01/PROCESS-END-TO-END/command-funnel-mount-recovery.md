# Deferred command window ownership

The captured shortcut carries the original window mount token, but the live `captureWindowMountV1` accepted only two arguments and ignored the issued token passed by the actual command caller. When a pane was removed and reopened before dispatch, it captured the replacement mount instead. Pan and utility could be sent to a different pane; tool selection and addressed commands could incorrectly acquire the replacement pane.

Restored the exact owner semantics found on authenticated g1-m21 (SHA-256 `30079cf0f2e34e1a8ddb9a57e98b815ac6ba49d209e600c6ac7670345ad3c9c5`): an explicitly supplied issued token, including null, is authoritative; only an absent token captures the current mount. Existing language-neutral `window-ownership.json` covers focus, removal and remount before and after issue; the test uses lodash `isEqual` for independent view assertions.

The focused command-funnel matrix was red, 4 of 53, in `20261228T174315705Z-90761-2wvx7e`; after the fix it passed 53 of 53 in `20261228T174429448Z-94876-i70adw` using the ticket late-renderer Vitest config.

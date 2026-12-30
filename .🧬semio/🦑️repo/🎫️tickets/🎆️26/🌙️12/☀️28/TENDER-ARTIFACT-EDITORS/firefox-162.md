# Firefox 162 and system WebKit

The installed Firefox runs the whole browser suite through Playwright's `moz-firefox` channel in a temporary profile, without extra downloads: `TENDER_BROWSER=firefox FIREFOX_CHANNEL=moz-firefox node 🧪️tests/browser.mjs <site>`. [firefox-channel.mjs](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/firefox-channel.mjs) keeps pages in the active window and types short text, because this Firefox sends no blur or change events otherwise. PDF viewing after a download is switched off in the test profile: by default every downloaded PDF opens in a new front tab and takes the focus, which made runs fail at random places. After that change six complete runs in a row passed on the staged site, and a seventh with direct pairing (`TENDER_PEERS=1`).

## Defects found and fixed

- **False save confirmation.** A save that lost against another tab was shown as saved although nothing was stored. Firefox 162 reports `complete` for a transaction that was committed explicitly and then rolled back; Chrome reports `abort`. `store.ts` no longer commits explicitly and treats any failed request as a failed save. The conflict dialog and the retained copy now work in Firefox.
- **Menu drawer.** Pressing beside the open drawer did not close it (`drawer.ts`).
- **Dark theme.** The page number in the PDF viewer was nearly white on white (`theme.css`). The PDF check now covers both themes in every browser.
- **Export dialog.** "Review before sending" could close by itself while the file check restarted (`app.ts`).

## Not covered

- Touch in Firefox: the driver sends no touch events, so the phone layout is clicked.
- System WebKit: [verify-system-webkit.mjs](verify-system-webkit.mjs) covers export and import of all formats, not the whole suite.

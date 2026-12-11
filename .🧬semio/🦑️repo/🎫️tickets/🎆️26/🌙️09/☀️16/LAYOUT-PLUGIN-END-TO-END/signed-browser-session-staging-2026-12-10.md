# Signed Browser Session Staging

The ticket launcher accepts an already minted product session record and exact Hub origin, then sets the same tab's sessionStorage using the product parser and serializer. It opens the actual Space route and activates the exact artifact row's Open action. The credential is not written to ticket output and is removed from the dev-server environment. The isolated fixture must retain its Hub while invoking the launcher, and pass the approved current publication and the environment described in browser-signed-stage.mjs and layout-published-browser.mjs.

Two stubbed route cases passed, as did a real local Chromium fixture verifying same-tab persistence, document-row activation, and no session in a second tab. These are isolated fixtures with dummy credentials; they do not prove the real Hub, current publication, Layout paint, upload, or Package journey.

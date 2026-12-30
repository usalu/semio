# Firefox profile audit

`🗑️generated/browser-matrix.json` records Firefox 1555 exiting before navigation with `Could not find profile folder`; its persistent profile path contains multiple emoji components. Chromium and WebKit pass persistence in that report. A non-ASCII path compatibility issue is plausible, but default-profile failure and this evidence do not establish its cause. An independent Playwright probe through the available Node REPL failed at module import (`./index.js` has no default export), before browser launch. No recovery has been verified; rerun the matrix with an ASCII-only profile path and browser debug logs using the repository-managed runtime before drawing a conclusion. No build, reinstall or source changes were made.

## Native replay

The local failure matches the headless launch case in [Playwright issue 42768](https://github.com/microsoft/playwright/issues/42768) and [Firefox bug 2062988](https://bugzilla.mozilla.org/show_bug.cgi?id=2062988). Passing `CFFIXED_USER_HOME` only to the Firefox test child, with an empty directory under the ticket’s generated folder, allowed the installed Firefox 157 to navigate and render the Note editor. It exposed both WebAssembly promise integration functions. The browser matrix now uses that isolated test home on macOS and removes it with the test profile. The user’s Firefox data and operating system settings were not changed.

The Firefox persistence replay passed all four checks without page errors. macOS applied a deny-delete ACL to newly created standard folders in the synthetic home. The matrix removes ACLs only inside that disposable home after Firefox closes, then removes the fixture directory.

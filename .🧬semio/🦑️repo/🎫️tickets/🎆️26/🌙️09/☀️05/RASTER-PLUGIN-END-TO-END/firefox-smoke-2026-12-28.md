# Firefox smoke mode

The release browser runner accepts `--firefox-smoke` after the packed-site path. It selects Firefox for the existing `verifyRasterSmoke` workflow, including PNG import, drawing, and exact undo/redo. The ordinary invocation still runs the Chromium release gate. Chromium CDP and `ps` measurements are optional diagnostics and are skipped for Firefox and Windows; failed measurement does not fail functional checks.

From the live checkout, run `SEMIO_LANGUAGE=en repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-release-browser.ts' '<packed-site>' --firefox-smoke`. The installed Playwright Firefox is Nightly 157.0. No browser was launched during this change, so Firefox compatibility is not established.

The JSON command-line fixture passed five assertions in both live and bundle, and Bun parsed the runner. Invoking the actual CLI with an unknown option failed at argument validation before any browser launch. Bundle sync touched only the ticket harness and its three CLI files.

## Local launch diagnosis

The Firefox smoke attempts with the default temporary path and a ticket-owned `TMPDIR` both exited before opening a page: Playwright Nightly 157 reported `Could not find profile folder` (runs 20261228T014300079Z-83322-xb5ktj and 20261228T014355523Z-89567-zz4rsq). The minimal `site/firefox-profile-probe.ts` created an explicit profile and called `launchPersistentContext`; the same browser exited with that message (20261228T014427172Z-91593-cbvd3n). The same probe under pinned Node 24.22.3 gave the same result (20261228T014540027Z-97927-gv77rj), so changing Bun to Node did not fix it.

The installed stock Firefox 162.0.1 accepted the same type of ticket-owned profile and started, but Playwright did not establish its Juggler connection within ten seconds (20261228T014513316Z-95572-g4u9nx). It is not a verified replacement for Playwright's patched browser. No download or Raster browser run was performed for this diagnosis. Firefox smoke remains blocked on a usable local Playwright Firefox installation; the logs do not establish the underlying installation fault.

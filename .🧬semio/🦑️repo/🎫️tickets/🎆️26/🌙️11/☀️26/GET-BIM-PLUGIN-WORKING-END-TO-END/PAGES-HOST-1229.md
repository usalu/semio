# 🛡️ Pages test hosts, 29 December 2026

The committed old side is `/Users/ueli/.sbct/pubtest`, identified by the parent as matching all 1,355 tracked HEAD blobs and executable modes with no extra non-Git files (receipts `20261229T113958732Z-24769-io6wpk`, `20261229T114010842Z-26234-9uxhj9`). Neither host was run against this folder in this work.

`site/pages-server.mjs` now uses raw Node HTTP request targets so literal and encoded dot segments are not silently normalized before validation. It refuses .git components, malformed encodings, backslashes, traversal and descendant symlinks, while resolving its owned root symlink for each request so `site/upgrade.mjs` can switch deployments. Its loopback fixture also checks Unicode asset access, gzip, ETag 304, HEAD and switching roots.

`pages-smoke.ts` uses the distinct shared `serveStaticSite` host. Before the fix a disposable probe demonstrated that direct .git was denied but a descendant symlink could serve a file outside the root (run `20261229T114232238Z-39579-vijxwh`). The shared host now resolves an allowed root symlink at server start, refuses descendant symlinks and validates raw segments, retaining ordinary asset and 404 behavior. Scoped consumer inspection found its own service entry and the static-site browser suite, in addition to this ticket's smoke test. These checks assume stable local roots: pathname validation does not make the server a sandbox against an adversarial writer racing filesystem operations.

## Loopback verification

Both commands used `SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/<script>` and exited 0:

- `site/pages-server-test.mjs`, run `20261229T114347938Z-46528-9acazu`: `PASS: metadata, malformed paths and symlink escape refused; release assets and root switching served`.
- `site/managed-host-probe.ts`, run `20261229T114347938Z-46529-omnf7m`: `PASS: managed host refuses metadata, traversal and descendant symlinks; root links and 404 behavior work`.

## Old/new invocation

Once the appropriate new candidate is accepted, run from the repository root with the ticket path substituted for `<ticket>` and a fresh ticket-generated work directory:

`SEMIO_LANGUAGE=en repo tools exec bun -- <ticket>/site/upgrade.mjs /Users/ueli/.sbct/pubtest <accepted-1228-format-candidate> <ticket>/🗑️generated/upgrade-committed en,de`

That script expects the new folder's `release.json`, so it is not the managed-candidate smoke. For the managed route the exact old/new argument order is:

`SEMIO_LANGUAGE=en repo tools exec bun -- <ticket>/pages-smoke.ts <accepted-managed-candidate> /Users/ueli/.sbct/pubtest`

The candidate and its acceptance pin are still required; these commands were not run. No browser was started and no Pages checkout was modified.

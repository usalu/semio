# Supplemental PDF file-privacy check

Ticket-only, opt-in and not part of Rel10's active groups. No real browser was launched for this preparation.

`sweep-file-privacy.ts` creates a neutral one-page PDF, opens it using the editor's file chooser, adds the fixed text “Privacy edit”, saves it, and asks both MuPDF and pypdf to verify source and edit text in the saved synthetic PDF. It starts `privacy-network-observer.ts` before navigation and keeps it through Save plus a brief observation interval. It uses the existing page-owned CDP target/worker attachment helper but does not use the normal journey session, whose console and document-record logs are unnecessary for this check.

The observer reads only each request's destination and method for immediate classification and retains bounded aggregate counters: page/worker, site/other-loopback/external/invalid/local-resource, and safe/unsafe. It never writes request URLs, query strings, headers, bodies, response bodies, or console output. A nonlocal destination, any other loopback origin, an unsafe method (anything other than GET/HEAD), a WebSocket/WebTransport, malformed event, observer error, missing dedicated-worker observation or aggregate overflow fails the supplemental verdict. Exact local static-origin GET/HEAD and local-resource URLs are permitted. Redirect requests are classified when CDP emits each request. The only document files written are the locally generated neutral fixture and its saved output, under the separate ticket-generated evidence directory. CDP itself may transiently deliver request metadata internally; this code does not retain or serialize payload fields.

The gate is a passive observation, not an egress blocker or an exhaustive security proof. The helper auto-attaches page-owned dedicated workers only: it does not establish coverage for preexisting or separately owned service/shared workers, child-target trees it does not attach, popups, browser extensions, other OS processes, DNS, WebRTC or traffic before observer attachment or after it stops. It does not inspect request bodies or queries and therefore cannot detect document data encoded in a same-origin GET; the policy deliberately rejects other loopback origins but cannot prove what a trusted local server subsequently does. A 1.5-second post-Save interval cannot rule out delayed traffic. Service worker persistence, multiple tabs, cold reload, other file formats and non-Chromium engines require separate controlled tests. No real user document should be used with this diagnostic.

Run separately with a loopback-served static candidate and a fresh output name:

```sh
PDF_PANE_URL=http://127.0.0.1:PORT/ PDF_JOURNEY_OUT=privacy-run SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea SEMIO_REPO_SELF_REINSTALL=off repo tools exec --light bun -- <ticket>/sweep-file-privacy.ts
```

The state directory above is machine-specific. `PDF_ACCEPTANCE_PYTHON` may select an existing Python with pymupdf and pypdf; otherwise the repository-managed oracle route is used. Other PDF overrides are refused. The output's `journey.json` contains only sanitized counts and phase/error categories, not request paths, hosts, queries or document contents.

## Lightweight verification

- Thirteen neutral URL/method vectors pass the classifier and an independent Python oracle, including external GET and POST, other loopback, credential-bearing URLs, WebSocket and local resources. Returned classifications contain no URL/query/body.
- A fake CDP page and worker exercise the actual observer: nine assertions pass, including disallowed counting and absence of sensitive test URL/body strings in its result. This is not a real browser/network test.
- Both TypeScript files pass Bun syntax transpilation. The neutral source is refused by the saved-file oracle; an independently edited fixture is accepted by both PDF readers.
- The first Bun test invocation was rejected by the repository tool because the test path lacked `./`; the corrected explicit path passed. No product, release group, watcher or startup transfer file was edited.

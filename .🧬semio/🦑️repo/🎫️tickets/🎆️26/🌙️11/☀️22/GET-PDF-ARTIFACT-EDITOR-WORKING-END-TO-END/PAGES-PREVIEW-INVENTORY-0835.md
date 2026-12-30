# PDF Pages loopback preview inventory

The local preview now opens an installed checkout using its deployment inventory. Only declared assets are eligible, and ordinary checkout notes and the deployment record itself are outside the served inventory. A Git checkout with a missing or invalid record is refused. A standalone staged site uses its regular public assets. Requests match normalized inventory keys, and selected physical file paths are checked again before streaming.

The neutral Bun fixture reproduced serving ordinary unowned files from its disposable checkout before the change. The new server serves the fixture's declared HTML, space-containing and Unicode JavaScript names, and the empty Pages marker with correct GET and HEAD semantics. The fixture verifies exclusions and rejects an invalid or missing deployment record. The real sealed-stage startup test and the real Bun browser-runner fixture both passed with the new server.

The complete installed checkout passed a first test on a fresh ephemeral preview, including 242 exact GET routes and the expected 404 for checkout metadata. The owned preview was restarted at the same permanent loopback origin. After restart the independent Node HTTP verifier again streamed and hashed all 242 routes, including the root index alias and 241 projected assets totaling 120,546,938 bytes. All statuses, expected content lengths and critical MIME types matched. No files in the installed checkout were changed.

[Loopback preview](http://127.0.0.1:52983/) · [Neutral fixture](static-server-surface.json) · [Server regression](static-server-surface.test.ts)

## Asset changes during a preview

The preview now records physical identities and file metadata for the declared assets at server startup. A same-size edit to an admitted fixture asset used to be served. The current server refuses that asset with HTTP 409 while keeping the unchanged index available. A real Bun runner fixture observed the same refusal during its job and independently rejected publication when the final inventory no longer matched. This check is an early drift guard for the held static site, with full SHA-256 verification before and after the acceptance group.

The owned preview was restarted on its existing loopback address. Independent GET verification again passed all 242 routes against the installed 241-file projection and its known byte total at 08:54 UTC.

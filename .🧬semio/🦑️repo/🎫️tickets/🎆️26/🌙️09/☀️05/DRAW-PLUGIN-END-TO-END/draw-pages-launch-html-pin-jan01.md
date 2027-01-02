# Draw Pages browser launch HTML pin

The Pages browser gate verified the manifest and loaded JavaScript but did not check the navigation document. Chrome and WebKit accepted a substituted, same-length HTML shell served with the original manifest and executable entry (`20270101T131754613Z-24381-ut94oo`).

The gate now requires a successful, unredirected root or index navigation within the pinned site and compares the exact browser document response with the index HTML size and SHA-256 from the admitted manifest. Direct launch and two-tab navigation reject bad launch responses before waiting on manifest or entry requests. The in-app upgrade observer also verifies the document captured during the reload.

The initial redirect assertion caused Node to spend time formatting the circular Playwright request when reporting a mismatch. A boolean assertion now reports the redirect without inspecting that request. The final Chrome and WebKit run passed the language-neutral substitution, HTTP 503 and redirect cases as well as the existing entry substitution case (`20270101T132108546Z-97801-pgv2q6`). The 12 unit tests passed, including a failed launch with no boot requests (`20270101T132155781Z-18030-o994be`). The real installed Draw preview passed authenticated cold boot and reload (`20270101T131943236Z-61386-qiu27t`), and the scoped whitespace check passed (`20270101T132155780Z-18031-vg69fg`).

The ordered watcher loads the updated browser files as it launches each probe. No release process was restarted. The new production candidate and full upgrade remain pending. A superseded synthetic browser test was stopped after its replacement passed (`20270101T132135303Z-9487-yh8oei`). The native release queue was still live and the Pages checkout held the preview (`20270101T132135302Z-9486-vlwlkr`).

In parallel the visible-pane probe retained the same screenshots and pixel assertions while replacing repeated fiducial scans with one pass. The independent Sharp comparison and synthetic benchmark are recorded in [the acceptance performance audit](draw-acceptance-batching-scope-jan01.md).

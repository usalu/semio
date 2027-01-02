# Ordered Draw frontend producer

`watch-draw-release-candidate-dec30.py --candidate <unused-short-name> --watch --ordered-frontend` waits for the existing pinned native run, verifies its managed receipt and complete browser generation, then starts the official governed frontend child. It streams progress, obtains the actual top-level managed run ID, requires a successful exact frontend command and its full publication inventory, and rechecks the native inventory. It refuses to modify the policy if the native pin or policy bytes changed while the frontend ran. After writing the new frontend pin by an atomic same-directory rename, it runs the existing held-Vite pack and release verifier. The existing concurrent mode remains unchanged. Candidate collision is checked before starting the child. Cancellation sends SIGINT to the child.

No managed producer was started or stopped while implementing this mode. The coordinator must replace and pin the watcher, acceptance and promotion receipts as appropriate. The policy comparison detects edits before replacement but, as with any compare followed by rename without a cross-process lock, callers must coordinate concurrent policy writers.

Neutral fixture `draw-ordered-producers.json` covers waiting or failed native, frontend failure or wrong command, changed native generation, and concurrent policy edits. The test also checks the exact governed command and missing/failed managed run headers. The prior SQLite-backed producer receipt cases remain shared by both modes. Tests passed: ordered `20270101T105334454Z-10116-fadgnd`, existing watcher `20270101T105301775Z-4345-5f9ljn`, acceptance `20270101T105301775Z-4346-o3pdnt`. The initial test-first run `20270101T105223378Z-289-tfb4at` failed before implementation.

The coordinator independently confirmed all 11 currently required Vite roots and owners were present (`20270101T105239244Z-2161-ojikpd`); this is cache custody evidence, not proof of the pending native generation.

## Live cutover

The concurrent frontend and its three idle downstream observers were retired by exact process identity before staging or promotion writes. The native producer kept its queue position. In the replacement chain the watcher starts and pins Vite only after the native browser generation verifies.

| Stage | Managed run |
| --- | --- |
| Native descriptor and Wasm | `20270101T103925219Z-15475-hldray` |
| Ordered Vite and candidate staging | `20270101T105400628Z-14209-0d3qnd` |
| Signed browser acceptance | `20270101T105407042Z-14615-tsio5o` |
| Local Pages promotion | `20270101T105422746Z-16371-xvrldz` |

The previous concurrent Vite run ended. The replacement chain and native admission wait were live at `20270101T105433007Z-17246-4selto`. The real distribution selector found 11 existing cache roots with matching owners and no missing listed files (`20270101T105239244Z-2161-ojikpd`); this was a presence check, not a current release. The watcher, ordered producer, signed acceptance and promotion suites passed 15 tests after cutover. The Pages checkout still contains the previous preview.

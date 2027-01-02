# Signed Draw stroke completion

The native actor's artifact lane publishes a receipt with its previous and committed generations. A mutating command can start at the previous generation and send the terminal page at the committed generation. The browser worker previously looked up every terminal using the admission generation, dropped the valid terminal after a mutation, and could still accept a page carrying the old generation.

The operation registry now keeps the original action owner for the renderer mailbox and tracks the exact current page generation independently. The frontier advances only after the current child acknowledges an artifact receipt that advances one generation and matches the admitted operation, its receiver, and its generation. A terminal must follow that receipt in page order. The completion can carry `artifactPublished: true`, validated through the action-handoff schema and the Backbone worker codec. Draw's signed pointer releases request operation completion and use this marker to settle the drawing watch without holding the pointer lane until the guest finishes. Refusals continue through the existing typed input outcome.

The shared fixture crosses generations above JavaScript's safe integer range, rejects mismatched source and operation receipts, and verifies that receiving a receipt without its exact acknowledgement cannot advance the frontier. Ajv independently validates the closed completion wire. The worker tests exercise real route decoding, the operation registry, and both actual acknowledgement polls in the reconciliation driver.

| Check | Result | Managed run |
| --- | --- | --- |
| Artifact-generation regression before the fix | Failed | `20270101T114142497Z-22235-d7m7fz` |
| Worker operation start, completion and mailbox | 23 passed | `20270101T114916744Z-65802-f4cqlk` |
| Wider actor suites | 80 passed, three hosted natural-source checks failed | `20270101T114258879Z-29754-kp7jwq` |
| Direct shell dispatch and owner checks | 15 passed after restoring both public module URL exports | `20270101T114916706Z-65804-47clgh` |
| Host effects and replay guard | 9 passed | `20270101T114748457Z-57781-gxvx1r` |

The ordinary actor route still needs its own exact publication witness in place of its aggregate-history fallback. A signed production browser journey is pending. The native producer was confirmed live in memory admission in `20270101T114916710Z-65803-t6j60z`. The bound frontend build and Pages staging are queued behind it.

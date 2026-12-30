# Preview frame failure recovery

The R237 progressive renderer could throw without clearing its pending job or exposing a failure. The separate fault-injection diagnostic demonstrated the defect; it does not establish the cause of the historical intermittent browser timeout. The R238-based ticket overlay handles failures during projection, rendering, and final canvas publication. It clears the pending frame, invalidates the pick generation and published frame, hides progress, restores focus from Stop, and displays a localized recoverable status. It does not change model history or source bytes and does not schedule an automatic retry. A later successful draw clears the status. Section failures retain the existing section error as well.

A previously displayed frame is conservatively unavailable for picking and PNG after failure. The synchronous path can partially overwrite the canvas, and the frame identity does not contain every paint-only input, including selection and surface edges; restoring it would require stronger equivalence and canvas custody proof.

`ifc-frame-error-overlay.ts` exports `appSource`, `indexSource`, `updates`, `files`, and `preimages`. The pure transformers compose with the R238 directrix-focus change. Guarded ordinary preimages and candidate postimages:

| Source | Preimage SHA-256 | Postimage SHA-256 |
| --- | --- | --- |
| app.ts | `2c02b5c30b834c025a80abc3c28be9d9c4b33dc02994a76314649ded9d95d99b` | `c3fc06976b20a695d4a14edc6326b818a940108335928c3df9f80f7a1a5862b5` |
| index.html | `12263b3549aa5883a010c69050c045e6449aa4655994a0d51a6ce5090502e2b9` | `3b52df4a7703bdc334e974adf4e50c30eaa2bc0221db6efad483d351077f78fb` |

The strict virtual-source TypeScript check passed in `20261229T201007372Z-86976-1wsswu`. A freshly built R238-based eight-file virtual package has inventory SHA-256 `63829388d005d4cf5a0b237f15edd9385577a21a2a922b90d000c7d9a280915d` (build `20261229T201007372Z-86977-yg0ubl`). Chromium ran the dedicated `ifc-frame-error-browser.test.ts` and existing `ifc-section-browser.test.ts`: 5 tests, 36 assertions passed in `20261229T201028247Z-89306-1bz8nm`. It exercises actual one-time progressive canvas failure in EN and DE, Stop focus restoration, exact native download, explicit Fit recovery, synchronous partial repaint and stale picking/PNG refusal, as well as ordinary section, textured section, and supersession. The R237 baseline failed the new progressive recovery case in `20261229T200916211Z-85445-prbn77` because no visible recovery element existed.

The regression deliberately injects exceptions in canvas painting. It does not claim coverage of every failure outside the draw preparation, paint, and publication boundaries, nor that a null visible canvas context is recoverable. The input application and HTML remain unchanged in this ticket.

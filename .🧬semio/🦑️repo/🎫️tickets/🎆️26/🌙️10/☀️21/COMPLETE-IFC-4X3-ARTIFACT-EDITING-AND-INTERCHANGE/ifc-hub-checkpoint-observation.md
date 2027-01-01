# Mounted checkpoint observation against the Hub manifest

The current Hub router exposes an authenticated document-scoped POST to /execution-target/manifest. Its bounded request is DocumentOpenIntentV1. The handler validates current authorization and directory state, then returns DocumentExecutionTargetLeaseFieldsV1 directly. The worker's open path already consumes this response with its production parser and bounded stream reader. This updates the premise of the earlier proposed selection response. [Earlier proposal](ifc-fresh-selection-owner.md)

The ticket adapter derives the fixed manifest and pair routes from the mounted actor's scope. It sends its client ID and current surface in the standard intent and reads the canonical pair only after matching the manifest's execution identity, authorization generations and full frontier to that actor. It reads the manifest again before releasing the independently verified bounded evidence. Cancellation closes late response bodies. The adapter receives the fetch capability of its owner. It does not expose a credential or accept a caller-selected URL.

Shared directory JSON and binary checkpoint fixtures drove six tests and 138 assertions, including the independent Node verification against the browser-compatible verifier and the actor mailbox. Receipt 20270101T052400241Z-74810-q1f8un. Focused strict TypeScript for the adapter and five preceding cases passed in 20270101T052329460Z-41914-sbbg3h.

The ordinary worker's private settled frontier and authenticated session are the remaining integration points. These tests use injected responses. Authenticated two-user acceptance remains open and still requires two mounted actor instances with matching release heads.

The ordinary worker already exports its browser-session operation fence and provides the tightly scoped Hub fetch. The document-query action owner checks the child pointer, activation and binding generations, and the painted surface revision. The check-in module keeps a separate exact acknowledged-frontier check. An authenticated observation should hold all three guards across both manifest reads, the paired body and final mailbox reply. Source inspection receipts 20270101T052611024Z-14459-s2xslb, 20270101T052630610Z-37421-mgj1yj and 20270101T052720922Z-96258-lcxpm7.

## Production worker connection

The ordinary TypeScript worker connects the observation to the cancellable document-query mailbox. The host captures the authenticated browser session, actor child and binding generation, painted surface revision, live socket and exact acknowledged frontier. It rechecks custody at the final reply. Ordinary guest queries still use their existing lane and wire format. The mounted-worker integration passed with the real session, manifest and pair parsers and fixture HTTP responses. The mounted observation suite passed seven cases and 163 assertions (20270101T053820224Z-35354-yc9iid). Focused strict TypeScript checked the modified worker and reservation files (20270101T053534113Z-10726-i83960). The restored byte-reference fixture made the existing seven draft-query cases executable again (20270101T053729379Z-19521-iu4ese).

The shared canonical pair transport now uses the framed wire limit on both TypeScript and Rust boundaries. The production browser bootstrap previously used the smaller decoded payload limit. The TypeScript cross-fixture checks and adapter ran together in 20270101T053035659Z-27271-u35d64. The matching Rust test was submitted through the repository test runner.

These runs cover the live worker code with fixture HTTP responses. The external proof still requires two distinct authenticated users on the same release IFC artifact.

The later test used the normal worker query handler and the browser mailbox through the real session implementation. The combined verification ran 53 tests and 732 assertions, including the native geometry and canonical pair boundary cases (20270101T054417764Z-87840-64w0mn). The direct Rust run 20270101T054218413Z-68160-yxwyrl passed the actual directory binary checkpoint fixture limit test.

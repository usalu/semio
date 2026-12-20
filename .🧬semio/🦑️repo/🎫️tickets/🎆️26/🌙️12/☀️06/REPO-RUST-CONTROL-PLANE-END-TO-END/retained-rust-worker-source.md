# Retained Rust Test Worker Source

The Process matrix worker already held the worker-local managed checkout through the checkout generation lease. The owner checks the physical directory, receipt origin, and sealed ledger digest and records a scoped holder. The former Process matrix wrapper verified checkout bytes and portable Node dependency links before and after the callback.

The checkout-snapshot owner now supplies the shared strict pre- and post-verification wrapper. It preserves receipt and ledger custody, checks physical directory and ledger file identity, and streams the exact ledger when a caller requires recorded regular files. Process matrix uses this wrapper and retains its Node dependency portability checks at both ends.

The Rust worker source boundary accepts the closed selector, locates the existing local generation from its digest, and requires immutable-file verification. The requested workspace manifest must be in the ledger before the worker callback begins. Metadata planning requires the actual selected package manifest and target source to be physical files in that same ledger. The callback keeps the scoped holder live through its continuation and refuses selector use after disposal. The origin checkout may continue changing independently.

This boundary is available for a future worker route. Fleet eligibility remains closed pending an admitted compiler and machine-local store, owned cargo metadata and test child execution, exact libtest terminal evidence, and a typed receipt bound to that execution. No worker or compiler was run.

## Verification

The exact retained worker and selector fixtures passed two tests and 137 assertions. The 11 worker vectors compare with an independent SQLite oracle and cover a different digest, live-origin changes, pre- and post-callback cut mutation, byte-identical physical replacement, excluded workspace manifest and target source, wrong source file kind, cancellation, and holder release. The other test retains the 28 selector vectors and the Ajv and Python oracles.

The affected existing Process matrix fixture tests passed four tests and 42 assertions, covering portable links and their streamed ledger, refusal before callback, exact cut rechecking, and terminal and disposal lifetime.

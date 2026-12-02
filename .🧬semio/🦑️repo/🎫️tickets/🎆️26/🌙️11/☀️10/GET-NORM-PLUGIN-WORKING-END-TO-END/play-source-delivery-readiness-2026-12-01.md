# Play Source and Delivery Readiness

`verify-standards-publication.ts` waits for five paired browser and active model receipts, but the readiness predicate tests freshness only for an optionally specified old `norm` hash. Existing Eurocode and Structural receipts already satisfy it even when their source sidecars are missing. The source-cohort verifier runs only after lane activation and all browser probes, so stale or mixed generations can start an expensive sweep and are detected late.

Run `verify-norm-source-cohort.ts` before acquiring the browser grant and again after the workflow. It compares each active model/browser receipt pair and asks the production source-verdict reader to establish that its source sidecar matches the current tree. `verify-play-components.mjs delivery` separately hashes the live HTTP responses for the descriptor, bridge, entry, generated binding and all Wasm against the paired browser files, and hashes the active model component against its receipt. Together these provide a lightweight current-source-to-served-bytes chain without a new native compilation. The existing final cohort check remains necessary because sources can change during the workflow.

This is a static workflow audit; no fresh five-component publication or live HTTP verification is claimed.

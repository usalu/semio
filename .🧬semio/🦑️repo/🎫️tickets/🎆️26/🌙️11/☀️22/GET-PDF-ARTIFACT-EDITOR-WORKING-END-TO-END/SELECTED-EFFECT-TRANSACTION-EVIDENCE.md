# Selected effect transaction prototype

`SELECTED-EFFECT-TRANSACTION.rs` is a ticket-only executable model, not an integration stage. It allocates a precisely sized destination vector using the global allocator and the matching `Vec` layout after a wallet quote. The original mixed vector remains unchanged through preparation. Cancel returns it with the original allocation; commit moves selected strings and ordinary effects in order, and reports original vector retirement. A denied cancellation or commit returns the transaction intact. The four big-endian revision lanes are scalar.

The model wallet is deliberately not the real `StepContext`; it cannot prove the actual original caller receipt, semantic work, allocator observer, receipt-post refusal, or automatic drop/cancellation safety. In particular dropping a pending transaction directly would release allocations without a wallet receipt. The source-owned destination needs a persistent carrier with a paid close path before integration; the model is not safe to mount. No claim is made for packed or fallible ordinary effects: they are represented by a move-only string, so real conversion requires independent preparation of those effects before committing or a stronger reversible carrier. The lifecycle check is represented by explicitly choosing cancel versus commit; this does not execute the actual lifecycle. No third-party or language-neutral fixture oracle is included.

Commands from this ticket directory:

- `repo capacity run --memory=256 -- repo tools exec rustup -- run stable rustc --edition 2021 --test SELECTED-EFFECT-TRANSACTION.rs -o '🗑️generated/selected-effect-transaction-test'` compiled successfully before a subsequent arithmetic hardening edit; the final file has not been recompiled.
- `repo capacity run --memory=256 -- '🗑️generated/selected-effect-transaction-test'` was admitted but blocked at the disk hard watermark (12.5 GiB free, 13.5 GiB required) and cancelled. No tests ran. Blocker `g1-m12-1362` was reported.

The earlier default rustup command was cancelled while waiting for 3584 MB of capacity; the 256 MB explicit capacity run compiled the earlier revision. No product files were mounted.

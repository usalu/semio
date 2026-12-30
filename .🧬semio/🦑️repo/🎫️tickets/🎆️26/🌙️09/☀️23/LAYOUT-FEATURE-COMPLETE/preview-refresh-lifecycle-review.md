# Preview refresh lifecycle review

- Render preparation advances the global card host pass. A pending preview job is evicted after eight passes without a turn, including passes belonging to unrelated mounts. Nine intervening renders can discard a slow card’s progress before its next refresh; a repeated interleaving can keep the card pending indefinitely. See render-work/🦀️.rs:74 and card-host/🦀️.rs:26,227-229.
- Pending instance IDs are retained in the thread-local refresh set until take_refresh. No Layout teardown call removes a pending ID, so closing before admission leaves the entry behind and may trigger an unrelated refresh if the ID is reused. See scene/cards/🦀️.rs:44-49,81-92.

This was a static review; no builds or tests were run.

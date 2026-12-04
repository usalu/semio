# Store Apply Receiver Lifetime

The original effect receiver supplies a fresh native control lifetime for each invocation. The apply driver formerly tied that lifetime to its action, whose original retirement loan is invariant, causing two compiler lifetime errors. The driver now reconstructs ordinary action variants inside the receiver callback, so their unused retirement-loan lifetime can be chosen independently. Original-close actions are rejected at this boundary and continue to use their existing dedicated retirement-loan callbacks.

Focused verification: `repo tools exec --light cargo -- check -p semio-os-store-paged-one-item --lib` waited for repository capacity behind multiple builds and was cancelled to avoid a duplicate cold build. No compile or replay result has yet been obtained; the integrated build must verify this change.

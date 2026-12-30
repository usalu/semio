# Promotion Reconciliation Proposal

Read-only in-memory merge of freshly read server and local versions. The patches are proposals only; they have not been applied or behavior-tested. Server and local source may move immediately after this comparison.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts`: server `d8035aeea9879d0c626b102a7601650c9673b23ab68faee2ec8f0ebb05fdd0fc`, local `d67f2d1a130911e10e3fd4e4904e6ce400ad939b6dd37f3ab00d4b737fa6c234`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts`: server `6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d`, local `6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts`: server `75f64c4e0b5cc09703853510d6c08ae4956b541acc2719bb4456a7ca2e904a1c`, local `a0a0619a45ed58764cc66b478a5f7f5c2e1428b2e2cbd3c23166108cee043afd`.

The candidate keeps the server retry loop, localized exact-source refusals, lease release and receipt preservation; the local watchdog wait, staged strictness and command-start checks; and the proposed two-phase capacity wait and readiness wait demand. It requires review and red-to-green tests including exact-source, retry, cancellation, staged leases and peer publication before use.

The three in-memory candidate TypeScript modules parsed with the existing Babel parser. This verifies syntax only, not type correctness or behavior.

The full direct, unsealed regression run at 03:44 produced 32 passes and 2 failures. Both failures throw `TypeError` because a numeric command-start time is passed as the fifth argument to the current `sealedExactSourceV1`, whose fifth argument is now a drift-session object. The refreshed proposal includes this stale call in its promotion merge; the local trampoline and two existing tests also retain timestamp arguments. The current implementation no longer tests capture time against command start. The earlier focused seven-test success does not exercise this incompatible path. Do not apply the proposal until the shared behavior, call sites and tests are reconciled.

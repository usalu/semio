# Promotion Reconciliation Proposal

Read-only in-memory merge of freshly read server and local versions. The patches are proposals only; they have not been applied or behavior-tested. Server and local source may move immediately after this comparison.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts`: server `d8035aeea9879d0c626b102a7601650c9673b23ab68faee2ec8f0ebb05fdd0fc`, local `d67f2d1a130911e10e3fd4e4904e6ce400ad939b6dd37f3ab00d4b737fa6c234`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts`: server `6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d`, local `6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts`: server `75f64c4e0b5cc09703853510d6c08ae4956b541acc2719bb4456a7ca2e904a1c`, local `a0a0619a45ed58764cc66b478a5f7f5c2e1428b2e2cbd3c23166108cee043afd`.

The candidate keeps the server retry loop, localized exact-source refusals, lease release and receipt preservation; the local watchdog wait, staged strictness and command-start checks; and the proposed two-phase capacity wait and readiness wait demand. It requires review and red-to-green tests including exact-source, retry, cancellation, staged leases and peer publication before use.

The three in-memory candidate TypeScript modules parsed with the existing Babel parser. This verifies syntax only, not type correctness or behavior.

At 03:52 this candidate used the current four-argument exact-source check instead of passing the older command-start timestamp as a drift session. An in-memory test adapter changed two existing test expectations from recapturing an unchanged older witness to reusing it, matching the current function and server promotion behavior, and removed the obsolete numeric fifth argument in that test. With those explicit adaptations, 34 direct unsealed tests passed with 152 expectations. The unchanged existing tests still fail, and the changed expectation is a semantic decision to review alongside the current server and local sources. The candidate and test adaptation are not applied, typechecked, sealed, or safe to publish merely on this evidence.

At 05:18 UTC the current exact-source implementation explicitly documents accepting an unchanged witnessed capture regardless of age. Its independent Ajv and SQLite vector test passed 1 test with 32 expectations. The older promotion test still passes a numeric fifth argument where the current API requires a drift session and expects recapture. This supports adapting those obsolete expectations, but it does not by itself verify the complete three-file reconciliation or current server heads; no additional promotion source has been applied.

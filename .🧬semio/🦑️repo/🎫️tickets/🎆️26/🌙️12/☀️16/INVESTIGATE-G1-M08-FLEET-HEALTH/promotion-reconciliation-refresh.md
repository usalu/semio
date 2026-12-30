# Promotion Reconciliation Proposal

Read-only in-memory merge of freshly read server and local versions. The patches are proposals only; they have not been applied or behavior-tested. Server and local source may move immediately after this comparison.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts`: server `d8035aeea9879d0c626b102a7601650c9673b23ab68faee2ec8f0ebb05fdd0fc`, local `d67f2d1a130911e10e3fd4e4904e6ce400ad939b6dd37f3ab00d4b737fa6c234`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts`: server `6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d`, local `6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts`: server `75f64c4e0b5cc09703853510d6c08ae4956b541acc2719bb4456a7ca2e904a1c`, local `a0a0619a45ed58764cc66b478a5f7f5c2e1428b2e2cbd3c23166108cee043afd`.

The candidate keeps the server retry loop, localized exact-source refusals, lease release and receipt preservation; the local watchdog wait, staged strictness and command-start checks; and the proposed two-phase capacity wait and readiness wait demand. It requires review and red-to-green tests including exact-source, retry, cancellation, staged leases and peer publication before use.

The three in-memory candidate TypeScript modules parsed with the existing Babel parser. This verifies syntax only, not type correctness or behavior.

At 05:22 UTC the current-source exactness contract was checked against its independent vector test. The server promotion test is contained in the local test, whose two additions need updated expectations for that contract. A new SQLite-backed holder test exposed that the local candidate restarted the wait clock; the refreshed proposal retains the server command-wide bound. An initial candidate test expected a busy result where the API correctly throws when no snapshot exists, so that assertion was corrected. The unchanged local implementation still fails the corrected bound test; the in-memory proposal passes 35 tests with 154 expectations, including the adapted older tests. Full typecheck and sealed validation remain outstanding.

At 05:23 UTC the guarded candidate and updated exact-source tests were applied after point-in-time server comparisons, verified content-addressed preservation of all peer and local preimages, current local hash checks, and a fresh unsealed daemon attestation. The actual checkout passed 34 direct unsealed regression tests with 152 expectations, including wait, deadline, cancellation, stage demand and current-source cases. The local mirror verified 2,083 payloads on the same hardware. The conflict remains held and no conflict resolution or daemon restart was performed. A subsequent readiness query could not read the fleet store; sealed validation and actual readiness are not established.

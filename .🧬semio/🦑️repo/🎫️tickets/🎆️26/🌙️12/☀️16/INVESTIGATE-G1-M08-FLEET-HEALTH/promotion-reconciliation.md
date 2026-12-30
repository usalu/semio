# Promotion Reconciliation Proposal

Read-only in-memory merge of freshly read server and local versions. The patches are proposals only; they have not been applied or behavior-tested. Server and local source may move immediately after this comparison.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts`: server `643559b076aaacd5fb1b2e7179106c38bfdeb73360319ef01b24c9e0083e0ac9`, local `d67f2d1a130911e10e3fd4e4904e6ce400ad939b6dd37f3ab00d4b737fa6c234`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts`: server `6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d`, local `6d23520148a62a4361df56687da2201ca6aecbf72e3ca578297c5b96fa44890d`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts`: server `35c2dec0970073366dd512549bf18157c2195d9beca7abc31725a6072751c5c5`, local `86a188348ad8d82e82c0df3064c201d5eb02e4b34ce213265f1e5db5417195f2`.

The candidate keeps the server retry loop, localized exact-source refusals, lease release and receipt preservation; the local watchdog wait, staged strictness and command-start checks; and the proposed two-phase capacity wait and readiness wait demand. It requires review and red-to-green tests including exact-source, retry, cancellation, staged leases and peer publication before use.

The three in-memory candidate TypeScript modules parsed with the existing Babel parser. This verifies syntax only, not type correctness or behavior.

At 02:45 the current server and local sources were compared again; the trampoline hashes had both changed since 01:06 and remained different. The refreshed full candidate parsed and passed 34 direct unsealed tests with 152 expectations. A separate minimal, additive three-file candidate was generated from the current local bytes and passed the same 34 tests / 152 expectations; the live stage-demand test still had one failure. Neither candidate has been applied or typechecked. The earlier 01:06 full candidate also passed 34 / 152 on its then-current inputs.

At 03:40 the local trampoline SHA had changed to `a0a0619a45ed58764cc66b478a5f7f5c2e1428b2e2cbd3c23166108cee043afd`; the promoter and applied promotion SHAs remained as above. The direct stage-demand fixture was rerun on those current bytes: ordinary command passed and readiness stage still failed (1 pass, 1 fail). The prior proposal is stale and was not applied.

At 03:40 the earlier minimal additive patch was loaded in memory against the changed trampoline. Its checked hunk contexts still matched, and the focused fixture passed 7 tests / 14 expectations, including the readiness-stage SQLite-holder wait; the concurrent change lies outside the patch hunks and was retained in that in-memory run. This does not refresh the server comparison, typecheck or authorize publication; the patch remains unapplied.

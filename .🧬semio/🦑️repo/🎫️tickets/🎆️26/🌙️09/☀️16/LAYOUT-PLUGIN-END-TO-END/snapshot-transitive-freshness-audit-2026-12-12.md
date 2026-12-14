# Snapshot Transitive Freshness Audit

Run 20261212T135451161Z-41370-o7mzll used d1a78930b1b8 and reported 551 unchanged while its aliased UI Tree view differed from live. Fresh run 20261212T142434269Z-60624-xp7pl5 used f44cbce2cc03 and passed after rereading seven churn files. The observation does not distinguish an absent or delayed journal event, a concurrent edit after capture, or an incomplete resolved closure.

Snapshot advance inspects named paths and journal events between periodic full listings; its consistency means journal convergence. Test-file used-scope discovery collects static import closure through the repository bare resolver and config imports, but does not visibly capture Vitest alias/plugin runtime resolution. A missing alias edge is a plausible hypothesis, not a proven cause.

A small schema-backed real snapshot and Vitest fixture should cover test to bare alias to nested dependency. Change only the transitive file without a journal notification and assert that the receipt distinguishes journal-only from verified closure, refreshes or refuses a stale proven scope, and honors explicitly held immutable cuts. Include unresolved alias and concurrent-edit cases. Record verification method and scoped freshness in the receipt; validate selected resolved dependencies rather than scanning the full checkout or loosening admission.

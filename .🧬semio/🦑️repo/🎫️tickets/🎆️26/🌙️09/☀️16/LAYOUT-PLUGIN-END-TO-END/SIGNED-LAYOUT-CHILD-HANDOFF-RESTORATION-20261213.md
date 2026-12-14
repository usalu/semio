# Signed Layout Child Handoff Restoration

Restored the prepared Layout readiness handoff in `dev/📸️cut/🟦️.ts` using the previous version retained under `.cache/f/lost/1797049995900-000000-g1-server` as a reference. The existing wire schema and regression scenarios were retained. The parent checks the child nonce, process, cut digest, profile, activation digest, and optional canonical Hub origin before browser work; child exit cancels that work. The child publishes readiness only under its received cut control.

`repo test-file` for `overlay-child.test.ts` and `layout-ready/🧪️tests/🟦️.test.ts` did not execute either test: the checkout test-file policy was rejected because `/pool` is not allowed. Targeted `repo typecheck --no-importers` passed for the cut module (zero errors; 49 diagnostics elsewhere excluded). The signed route and prepared dispatcher are being restored separately.

## Signed Route and Browser Orchestration

Restored the signed route in `dev/🟦️.ts` and browser orchestration in `dev/🎮️playground/📸️prepared/🟦️.ts` using the saved versions at `.cache/f/lost/1797049995904-000000-g1-server` and `.cache/f/lost/1797049995892-000000-g1-server` as references. Browser preparation precedes cut custody, while the Hub and verified Layout listener share its retained overlay and activation digest. Current CAD emitter selection and retained overlay APIs were preserved. No product launch was performed.

The targeted prepared-module `repo typecheck --no-importers` stopped before diagnostics: four generated inputs were stale and the generated-owner verifier failed on `TYPECHECK_OWNER_VERIFIER_V1.target`. Four inputs also changed during the run, so the snapshot result would not establish the live tree.

# Signed Guest Refusal Classification

The real BrowserActorActionMailboxV1 validates the complete response owner and rejects its promise for a matching rejected result. Thus direct program dispatch's old resolved-result guest-refusal branch cannot see a real mailbox rejection. Its generic Error catch could classify guest message text containing “queue full” as a transport queue failure and lose the app's declared localized fault notice.

The mailbox now rejects a matching worker result with a private Error subclass; exported browserActorMatchedRejectionReasonV1 reveals its reason only for that matched subclass. The existing public SDK requests barrel explicitly reexports the accessor. The direct program catch reads this accessor before fallback transport classification, applies the existing bounded guestRefusalFaultV1 parser and notice policy, and preserves rejection propagation when propagateFailure is true. Other mailbox callers (intent and segmented download) continue receiving rejected Error promises; no outcome or ownership semantics changed. The subclass is not a native cancellation lifecycle and does not add one.

The staged real-mailbox + direct-route red run 20261213T182551330Z-10489-rpm62v returned queue-full instead of the expected dispatch-failed for a matched guest fault. The final branded staged green run 20261213T182853522Z-14122-05ufuw passed under 256 MB; a previous 12198 run incorrectly overlaid the package barrel with a second module instance, and was corrected to patch the three exact paths.

Maintained `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏁️operation-fault-settle/🧪️signed-guest-refusal.test.ts` and the extended neutral `🔣️.json` ran against live product sources in 20261213T183026489Z-15503-7lj4uc (512 MB, one test, 18 assertions). AJV independently validates actual worker result shape; tests cover foreign activation refusal, matched guest code, user/gesture notice, an unmatched forged generic Error, real queue-full and propagateFailure. No browser or signed native worker run is claimed.

Verified SHA-256: mailbox module ba15edf777d8e210c3e702a7262a90866251fe386de88d7142c24bf4af744a34; SDK requests barrel 9404ebe79718f5e9cdfa5f3da9c481f9b8c3cf9d2f6caeeae740de225096bf55; program-dispatch 50ed82f29b3389ecc10649cdab46605965b2f66f7beaeafa43e5d490cc0755de; maintained test ff1a5ca1a57f7b1b59bb9e7f4b1690556728a29fe6ffee669b7c1829fc846b0e; fixture 5bc1dcee76b5ac25fb0c709635cee309110ba65989f625c15a0b9931f6f33f21.

## Exact live source and scope

- `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts` — matched-owner rejection branding and accessor; SHA-256 ba15edf777d8e210c3e702a7262a90866251fe386de88d7142c24bf4af744a34.
- `🧰️framework/📦️packages/🟦️typescript/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts` — explicit SDK accessor export; SHA-256 9404ebe79718f5e9cdfa5f3da9c481f9b8c3cf9d2f6caeeae740de225096bf55.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts` — direct signed command catches only branded guest refusal; SHA-256 50ed82f29b3389ecc10649cdab46605965b2f66f7beaeafa43e5d490cc0755de.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏁️operation-fault-settle/🧪️signed-guest-refusal.test.ts` — SHA-256 ff1a5ca1a57f7b1b59bb9e7f4b1690556728a29fe6ffee669b7c1829fc846b0e; same directory `🔣️.json` SHA-256 5bc1dcee76b5ac25fb0c709635cee309110ba65989f625c15a0b9931f6f33f21.

This only fixes local handling of authenticated signed action refusals. It does not expose admitted native progress/cancellation/terminal for the signed worker, does not prove signed relay convergence or two-client collaboration, and no signed browser or two-client scenario ran after this change. The earlier signed lifecycle audit remains open in signed-actor-typed-cancellation-audit-2026-12-13.md.

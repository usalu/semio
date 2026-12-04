# Sealed Completion Regression

`sourcing-completion-sealed.test.ts` loads the actual browser-completion candidate in memory alongside the source-cut candidate. A small isolated Cargo workspace goes through the real issued invocation, exclusive preparation batch, source-cut capture, preparation receipt and seal. It proves that the resulting live proof is accepted by the real proof verifier, that the candidate rejects a forged completion with that proof, and that the proof expires when its cut scope closes. The preparation command is a local fixture that writes the lockfile; it does not claim to compile or publish a component. No production source or live service is modified.

Verification: `repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/sourcing-completion-sealed.test.ts'` passed: one test, three assertions. An initial run detected a lockfile captured before preparation; the fixture now creates its lockfile before capturing the cut. One rerun timed out while the machine memory guard suspended the process; the final run passed in 2.09 seconds. The normal `repo test-file` entry waited for unrelated broken concurrent edits and was cancelled.

This is a partial regression, not evidence that genuine completion issuance or activation succeeds. Remaining gates:

1. Produce a genuine browser completion through the candidate publication path using a real issued proof and funded artifact source, destination and vendor readers; do not inject or forge the private completion map. The existing real seal fixture alone cannot issue this token.
2. Stage a valid small component and support/font artifact group with genuine ownership, provenance, receipt, inventories and leases, then activate with the original invocation and matching proof and verify the receipt is published.
3. After issuance, alter staged module bytes, invoke activation again, and verify it rejects the changed digest/length before receipt publication. Cover foreign invocation, foreign proof, foreign plugin, cancellation and expired proof using actual producer tokens.
4. Exercise extension destination publication with the final lock-order candidate and verify no retained group-reader/exclusive destination deadlock. Validate complete driver outcomes and group resource budgets before applying the production patches.

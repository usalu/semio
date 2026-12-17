# Cargo Output Path Refusal

Ticket-only `stage-cargo-path-diagnostic.mjs` stages the compiler-output guard, bilingual native-build text, and existing fixture-based focused test. The existing physical guard remains authoritative: only its specific length refusal is translated, with package, crate and UTF-16 code-unit count. Other refusals propagate unchanged, and the diagnostic includes no absolute path. It does not alter the global limit.

`repo tools exec --light bun -- test --test-name-pattern 'a transitive overlong' <ticket>/staged-cargo-path-diagnostic.test.ts` passed one focused test with 11 assertions: transitive unit identity and precise first refused length, both localized messages, no path disclosure, and admitted compact backing. The fixture and guard count UTF-16 code units, consistent with the physical guard. No production files were changed.

# Publication Readiness Gate

The guarded Play workflow recognizes a staged module only when its receipt exactly matches the receipt in an active component-model generation and its bridge, wrapper, and browser core are present. The fixture covers a valid pair, stale generation, mismatched receipt, and missing browser artifacts.

Validation: `repo tools exec bun -- test ./<ticket>/publication-readiness.test.ts` passed (1 test).

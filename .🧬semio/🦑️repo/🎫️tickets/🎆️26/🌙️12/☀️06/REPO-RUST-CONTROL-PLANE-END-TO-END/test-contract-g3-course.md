# Test Contract Migration: g3-course

Group `g3-course`: 22 cases under `🧰️framework/🛍️products/📚️course/🧪️tests/`.

## Result

- Contract probe over the product (`repo tools exec --light bun -- contract-probe.ts "🛍️products/📚️course/🧪️tests"`): `cases=22 blocking=0`.
- `repo run @semio-tech/repo-test-domain:test-parity -- quick --case <slug>` for the new or rewritten cases: see "Verification status" below.
- `repo typecheck` on the new adapters: see "Verification status" below.

## Fixtures

The 22 fixture directories moved from `📚️course/🧫️fixtures/` to the owner location `📚️course/🧪️tests/🧫️fixtures/<case>/`. References were rewritten in place (no copies): Rust unit tests of validation, sheet and the teaching proctor crowd view, Python `@see`s, TS/TSX tests and kits, project input globs of the proctor package, the course README. A feature mentions each `shared://` URI without punctuation glued to it, because the discovery parser takes trailing `.`/`:` as part of the name.

## Cases

| Case | Oracle | Adapters | Notes |
| --- | --- | --- | --- |
| 15 fixture-only cases (challenge-rules, answer-validation, sheet-assembly, seeded-randomness, badge-rules, leaderboard, shared-presence, crowd-view, sorting-concordance, matching-concordance, profile-similarity, wire-version, schema-conformance, learner-lifecycle, identity-shapes) | unchanged | unchanged | Only the fixture location was broken; fixed by relocation. |
| assignments, clips | ajv (JavaScript, registry entry of the course oracle manifest) validating the normative JSON Schema | TypeScript subject and oracle | Legacy vitest assertions became scenario handlers returning a deterministic `{accepted, view}` projection. |
| balanced-pools | python-jsonschema Draft7 plus numpy MT19937 reference of FNV-1a seeding, shuffle and deal | TypeScript subject, Python oracle | Legacy vitest replaced. Python oracle executed locally with the repo venv: all six handlers ran. |
| zipf-pools | numpy MT19937 reference deal and an exact Fraction bitmask DP of the inclusion probabilities, tolerance 0.025 over 6000 deals | TypeScript subject, Python oracle | Statistical checks made differential by dealing the same seeds. All five Python handlers ran locally. |
| shared-borders, onboarding, assignment-clip-pages | `@no-oracle-course-react-ui-structure` (new decision, substitute `specification-vectors`) | TypeScript subject only | Markup, pages and dialog policy of the renderer have no third-party statement. React, jsdom and lightningcss are measuring instruments, not judges. Legacy `.tsx` tests were deleted and removed from the course-react vitest include list. All scenarios are `@mode-conformance`. |

## Manifest edits

`📚️course/🔮️oracles/🔣️.json`: oracle entries for ajv and the Python oracle packages and the `course-react-ui-structure` no-oracle decision.

## Verification status

The host is memory-starved: every `repo` run queued on capacity for many minutes (`not enough free memory`), so the 22-case probe only completed after switching to `repo tools exec --light`. The parity runs and `repo typecheck` were queued behind that; at the time of writing the results were not yet in. The three jsdom/React adapters (shared-borders, onboarding, assignment-clip-pages) have never been executed: it is unverified that bun loads `@semio-tech/course-react` under a JSDOM window set up by hand, and that the exact component props and anchors asserted match the renderer (they were ported from the legacy vitest tests, which ran under vitest's jsdom environment and testing-library). If a parity run fails there, the cause is the global setup or a prop mismatch in those three adapters, not the contract.

## Remaining breaches and gaps

- No blocking contract breach remains in the probe.
- No Rust adapters were added for the migrated cases (assignments, clips, balanced-pools, zipf-pools); the Rust cores keep their cargo unit tests, which now read the relocated fixtures.
- Teaching `📐️adaptive-layout` still carries a stale `@see` to the old fixture path (outside this group, doc comment only).

# Lane test-registration
`A` = `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms`, `S` = `A/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Done
- TS targets run what `A/🧪️tests/🔍️discovery` finds: every module under `🧪️tests` importing `test`/`it`/`describe` is a suite; every exported `test…` function of the others runs through `A/🧪️tests/🧩️functions`. No hand list; hand entries removed from the consumers suite.
- Rust `test`/`check` take crates from the workspace members (viewer, patch-tests, commands-try were missing).
- New target `@semio-tech/forms-forms-rs:test-cases` (platform parity, exhaustive) for the two `S/🧪️tests/*mutate*` cases; declared in `metadata.semio.testCaseOwners`, which the orphan finder (TS + Python) now counts. Their two `orphans.json` entries are gone.
- Third-party oracle for `forms-1-mutate`: fast-json-patch + Ajv, one applied vector per kind (`…/🔧collection-edits`), Rust law in `S/🧬️schema/🧬️mutations/🧪️tests/🔬️unit`.
- Audit: the "19 suites never run" was overstated (most ran through consumers); not run were answering, templates, report, demo, demo-session, Try window. Substring-only assertions were not reviewed.
- Break proof (`registration-break-proof.py`, mirror outside the tree): every suite and oracle module fails when its expectations are inverted, except helpers without expectations (neutral, scale generator, discovery), the functions runner and the consumers package test (already failing).

## Suites (`ts-tests.sh`, last run 2026-12-23 ~22:05; declared target `@semio-tech/forms-js:test`)
| Suite | Result |
|---|---|
| S/✍️answering | 8 pass |
| S/📚️examples/🎬️demo | 1 pass |
| S/🖼️assets/🧩️templates | 6 pass |
| S/🚪️io/💾️binary/🧬️mutations | 4 pass |
| S/🚪️io/📝️text/…/🔣️transport | 1 pass |
| S/🚪️io/📝️text/🧪️tests/🔣️schemas | 23 pass (break run) |
| S/🚪️io/🪶️sqlite/📸️snapshot | 18 pass |
| S/🧬️schema/📨️response/📊️report | 5 pass |
| S/🧬️schema/🧪️tests/🐘️scale | 6 pass |
| S/🧬️schema/🧪️tests/🧪️change-block-field | 4 pass |
| S/🧬️schema/🧪️tests/🪶️consumers | 1 pass, 1 fail (`@semio-tech/forms-js` not resolvable without a built package) |
| S/🧬️schema/🧬️mutations/🧪️tests/🔧collection-edits | 1 pass |
| A/🧪️tests/🔍️discovery | 2 pass |
| A/🧪️tests/🧩️functions (27 oracle functions, incl. set-try-value, Try window, config, viewer) | 27 pass |
| S/✏️editor demo-session example | 1 pass at first run; since removed by another lane |
| test-cases: `mutate-forms-1` oracle phase (Python) | 22 pass, 1 fail `identity-round-trip` (unread carrier text) |
| test-cases: editor-config case | not exercised in oracle phase (recorded no-oracle); subject not run |
| Rust crates, `@semio-tech/forms-forms-rs:test` | not run (shared loop only checks) |

## Open
- Consumers package test: run `forms-js:test` to see whether the built binding resolves it; that run waited for host capacity and was stopped.
- `test-cases` subject and parity: stopped unfinished; `identity-round-trip` of the Python reference needs the codecs-text/model owner.
- Rust tests, including `collection_edits_match_the_third_party_patched_vectors`: written, not compiled.
- Platform catalog and `KINDS` of `mutate-forms-1` lack `change-step-condition` and `change-form-setting` (need per-kind vectors).
- Contract facet: config oracle surface "🎚️config" rejected, no runtime inventory, python oracle does not cover `forms-response-events`, many `testing/layout` breaches.
- Repo orphan law fails on 141 unlisted Rust test files outside Forms.

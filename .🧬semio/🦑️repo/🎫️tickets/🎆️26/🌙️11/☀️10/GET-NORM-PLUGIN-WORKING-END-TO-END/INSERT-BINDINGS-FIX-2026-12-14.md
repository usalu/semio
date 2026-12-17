# Insert bindings feature fix (2026-12-14)

## Cause
The census was intact: a probe (`insert-bindings-probe.test.ts`) found 239 rules in the Rust edit-rules, 239 in the fixture, no missing, stale or changed rows, and every payload schema file exists. The en1997, en1998 and en1993 renames did not break the bindings.

The failing law was "every insert mutation yields a default row the strict item schema accepts". It failed for two EN 1998 tank-shell rows, `tankShellAssessments` and `tankShellAssessments[].sections`. The generated EN 1998 schemas now express the tank-shell choice fields as closed patterns: `scope` as `^(?:unconfirmed|cylindrical-steel)$` and `quality` as `^(?:unconfirmed|normal|quality|very-high)$`. The test's `seed()` knew `enum`, `const` and `default`, but seeded any other string as `""`, which the patterns reject.

## Fix
`✏️s/🔌️plugins/📕️norm/🧪️tests/📥️insert-bindings/🟦️.ts` gained `closedChoice()`. A string schema whose pattern is exactly `^(?:a|b|...)$` now seeds its first alternative, the same as `enum[0]`. Strict validation is unchanged. The fixture and the count of 239 stay as they are, because they already matched.

I did not hand-edit the generated schema JSON, because the generator is cargo-driven and cargo was off limits.

## Result
`repo test-file -- "✏️s/🔌️plugins/📕️norm/🧪️tests/📥️insert-bindings/🥒️.feature"` passes 3 of 3.

The kept probe is `insert-bindings-probe.test.ts` in this folder. It diffs the Rust rules against the fixture. The scratch folder is removed.

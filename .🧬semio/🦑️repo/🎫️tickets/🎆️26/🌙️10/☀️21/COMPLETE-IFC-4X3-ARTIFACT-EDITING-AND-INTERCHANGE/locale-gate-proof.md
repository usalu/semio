# Live-gaps locale mismatch: guarded proposal

The managed run reported `unknown-placeholder:passed:count` for the Cargo manifest and library import live checks. Current `🏗️build/🚉️land/🩺️live-gaps/🟦️.ts` contains exactly one call:

```ts
notice(say(language,gaps.length?"gaps":"passed",{check:name,count:gaps.length,seconds:seconds()}));
```

The `passed` entries in `🩺️live-gaps/📖️texts/🔣️.json` contain only `check` and `seconds` in both English and German; `gaps` also contains `count`. The real renderer rejects extra values. When zero gaps are returned, rendering throws inside the check's try block; its catch prints NOT RUN and returns an empty result. This means the log does not prove that the underlying check failed or was skipped before the rendering error. A nonzero gaps report has matching placeholders.

Guarded proposed replacement, subject to owner reconciling the current live source and capture before landing:

```ts
notice(gaps.length?say(language,"gaps",{check:name,count:gaps.length,seconds:seconds()}):say(language,"passed",{check:name,seconds:seconds()}));
```

This changes neither catalog text nor strict placeholder validation. The owner should add a regression at the live-gaps seam that checks that a successful zero-gap check emits the passed message rather than NOT RUN in both languages and that a nonzero finding remains blocking. Recheck the exact call and catalog before editing: fleet tooling is changing concurrently. A read-only claim lookup reported no owner, but explicitly warned that its store was incomplete, so it cannot establish exclusive ownership. The actual captured image bytes were not independently located; the run error and reproduced current caller match, but image identity is not proven.

## Isolated proof

`locale-vectors.json` holds four language-neutral input/expected-output vectors: zero and two gaps in English and German. Run `repo tools exec --light bun -- '<ticket>/locale-proof.mjs'` from the repository root. The script guards that the exact current caller appears once, uses the current real catalog and `textV1`, proves the existing argument set throws on zero gaps in both languages, then verifies the proposed branch-specific arguments for all four vectors. Independent simple interpolation also yields the expected vector text. On 2026-12-30 it printed: `4 bilingual vectors passed; old zero-gap call refused in both languages`.

This is a focused renderer-level proof, not an integration run of the proposed edited check. No shared source or captured image was edited and no landing or heavy compilation was launched.

## Separate stage (2026-12-30)

Repo land checkout created `🗑️generated/locale` with preimages for the live-gaps caller, its test and its fixture. The staged caller replacement was guarded by exact single-match preimage. The staged test exercises all three zero-gap checks in both languages against fixture strings. The stage is separate from the native IFC stage. No live source has been edited.

`locale-overlay-proof.mjs` uses the real staged implementation with unchanged imports resolved from the live tree. It passed, printing `staged landLiveGapsV1: six success messages pass in en/de`. This light proof is not the official stage test or landing gate. The official focused `repo stage test` was cancelled without a verdict after waiting over a minute; fleet status then showed negative spare memory and two capacity waiters. It was cancelled to avoid competing with the queued native Cargo work. The original renderer-level proof demonstrated the old call's refusal before this change. Run the official focused stage test and landing after capacity permits, and inspect current bases/claims first; do not bypass a failed landing.

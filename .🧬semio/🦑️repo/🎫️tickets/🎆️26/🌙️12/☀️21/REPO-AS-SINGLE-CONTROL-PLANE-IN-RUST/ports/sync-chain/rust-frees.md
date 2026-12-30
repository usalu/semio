# What Rust no longer reads, and JSON rows Rust changed (slice 2, 2026-12-22)

## Freed (delete or trim once TypeScript and Python no longer read them either)

- git schema: Timing `retryMilliseconds`, `maximumRetryMilliseconds`, `observedKeepMilliseconds`.
- git fixtures: `🧭️pure.json` rows realm, checkout, branches, retries; `🪟️view.json`; `🧽️view-scratch`.
- engine: schema `packCheckBytes`; fixtures `🕰️waiting-pack.json`, `🧾️loose-objects.json`, `📮️stage.json`.
- the packgate schema and fixtures.
- daemon Activity schema: `absorb`.
- texts: `git.error`, `git.loose-drained`, `git.stage-waiting`, `git.say`, `daemon.pack-check.progress`; `git.repaired` lost `{count}`.
- attest fixtures `🔣️.json`: `gitComparisons`, `views`, `bucketing.gitPaths`, `bucketing.views`.
- attest schema: `head`, `indexTree`, `view`, checkpoints `git` and `view` (no daemon writes them).

## Changed by Rust

- `🔍️verify/🧪️tests/🔣️.json`: rewritten without `.git` rows and `objects`.
- `🚧️boundary/🧪️tests/🧫️fixtures/🏠️machine-local.json`: new.
- `🏷️apply-class.json`: only classes 0 and 1, `.git` rows and the pack order removed. TypeScript `applyClassV1` and `applyOrderV1` still have four classes and the pack order.
- repo-cli replica-verbs schema, native status: `git` replaced by `behind`.

## Rows that still need their owner (Rust tests read them)

- attest fixtures `verdicts` and `agreements`: `expected` still holds `view` on every row and `head.commit`, `indexTree`, `view.digest`, `guards.caseMismatch` on some. `every_fleet_verdict_vector_is_reproduced` and `every_agreement_vector_is_reproduced` fail until they are rewritten.
- book witness `📇️book/🧪️tests/🔣️.json` (`.cache/f/index` rows): no Rust test reads it.

## Not done, needs a decision

- `🩺️attest/🌳️views/📊️counts` and the fleet-status worker trees (`📥️readers/🩺️workers/🌳️trees`, its judge, the `tree` column) compare views that no daemon attests any more. The column stays empty. TypeScript `🌳️views/🟦️.ts` is already deleted while `📥️readers/🟦️.ts` still imports it.

# boot-schema-reads red on the live tree (2026-12-22)

Package: `~/.local/share/semio/boot-schema-reads-fix/` (`README.md`, `manifest.json`, `files/`, `files-ff/`, `base/`, `scripts/`, `logs/`). Nothing is landed.

## Cause
Three TypeScript modules (`⚓️durable`, `🧯️delete-breaker`, `🧵️module-hold`) read `Finding.properties.en.maxLength` of the schema of `🛡️resilience`
while they load. The Rust twins embed it at compile time and are not affected.

Proven on copies: schema file absent gives `ResolveMessage`, schema without `Finding` gives `TypeError`, for each of the three. After the fix all three load in both cases.

## Live now
No real risk of a worker not starting tonight.
- The native daemon is not affected.
- The TypeScript chain `📜️script.ts` → supervisor → `⌨️command` → `🔁️replica/🟦️.ts` loads the three: script-engine machines and `replica` commands.
- It throws only with a resilience schema from before `Finding` existed (2026-12-09). The supervisor then tries sealed and store code, not a fallback value.
- With the schema file absent, `🛡️resilience/🟦️.ts` fails on its own, so this change of g1-m22 adds nothing there.
- Sidecars, boot entry, `🩺️attest`, readiness and `🛡️resilience` do not import the three (static and literal `import()` walk).

## Fix
`FINDING_TEXT_MAXIMUM_V1` in the new leaf `🛡️resilience/📏️finding-text/🟦️.ts`, with a test against the schema and Ajv. The three modules import it.

## Tests (pass/fail, bun 1.4.2; `before` on the live base ran with bun 1.3.14)

| file | live before | live after | ~/.ff before | ~/.ff after |
| --- | --- | --- | --- | --- |
| boot-schema-reads | 2/1 | 3/0 | 2/1 | 3/0 |
| durable | 8/0 | 8/0 | 8/0 | 8/0 |
| durable power-loss | 2/2 | 2/2 | 2/2 | 2/2 |
| delete-breaker | 9/0 | 9/0 | 9/0 | 9/0 |
| delete-breaker ledger | 3/0 | 3/0 | 3/0 | 3/0 |
| delete-breaker replica | 10/0 | 10/0 | 11/0 | 11/0 |
| delete-breaker audit-contract | 0/1 | 0/1 | 0/1 | 0/1 |
| delete ledger | 4/0 | 4/0 | 4/0 | 4/0 |
| module-hold | 10/0 | 10/0 | 14/0 | 14/0 |
| module-hold replica | 4/0 | 4/0 | 4/0 | 4/0 |
| finding-text (new) | - | 2/0 | - | 2/0 |

Red before and after, not from this change, cause not examined:
- power-loss: "catches an apply that skips the fsync of its bytes before the rename" and "catches an apply whose rename is not made durable before the state row that names it" report no failure. Seen under bun 1.3.14 and 1.4.2.
- audit-contract: a row of `ledger-parity.json` marked valid is refused by the ledger `Row` schema.

No TypeScript test fails because of `finding_text_maximum`: it is a Rust export, and `📒️journal/🚧️faults` in live and `~/.ff` now has it.

## Found on the side
`~/.ff` `🛡️resilience/🟦️.ts` line 676 reads its own `FindingBoundPolicy` while loading (not in live). Without that definition `⌨️command` throws.
The law test does not see own-module reads. Fix it before it lands.

## Assumed or untested
- Rust was neither changed nor compiled.
- No typecheck and no `repo` test discovery run for the new folder.
- Which workers run the script engine, and how old each worker's schema is, was not checked.
- Tests ran in copies holding the import closure, with `node_modules` linked from live.
- Overlap with the rebaseline work: none in files. `🔁️replica/🟦️.ts` and `🛬️materialise` import these modules; no export of them changed.

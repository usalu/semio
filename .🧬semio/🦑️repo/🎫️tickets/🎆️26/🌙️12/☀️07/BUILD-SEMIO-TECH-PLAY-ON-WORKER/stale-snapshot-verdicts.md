# Stale Snapshot Verdicts

## Finding

Two snapshots exist and the run log text mixes them.

- The **implementation snapshot** (sealed tool code, `🏛️sealed`) is what "The live tree is not promoted ... Running the sealed snapshot X ... information only" is about. A blocked promotion keeps the last good tool snapshot, which can be many hours old (the example run shows 20 h). Only the tool (parent process) is old.
- The **source snapshot** (`📸️snapshot`) is what the tests run on. It is captured from the live tree at command start, so it contains the agent's edits. The parent compares the files the command used with the live tree afterwards (`snapshotJudgeV1`: `valid` / `void`).

Gap that gave false verification: a `void` judgement (a used file differs between live tree and snapshot) was only a notice. The child's "passed" line stayed and the exit code stayed 0. The implementation fallback was announced only at the top of the log and never joined to the verdict.

## Rule

A `test-file` verdict is reported only when every used file (the requested test files and their import closure) is byte-identical between the live tree and the source snapshot that ran. Otherwise the command ends with exit code 78 and a structured `stale` verdict. When the implementation also fell back to a sealed snapshot, the verdict names the blocking half-written file(s) and the age of that snapshot.

A partial implementation snapshot that excludes the broken file is not possible: the door and kernel closures are computed by the import scanner and a broken module inside a closure cannot be left out, so promotion stays all-or-nothing. The rule above applies instead.

## Design

- Schema first: `📸️snapshot/🚫️stale-verdict/🧬️schema/🔣️.json` (exit code 78, declared operations `test-file`, shown files and blockers, closed `Document` schema).
- `snapshotStaleOfV1` is pure: `void` judgement of a declared operation gives the document, anything else gives nothing. `snapshotStaleLinesV1` renders English and German sentences (texts in `📸️snapshot/📖️texts/🔣️.json`, keys `stale.verdict`, `stale.implementation`); the JSON document is printed once after them.
- `📸️snapshot/🟦️.ts` uses it after `snapshotJudgeV1`: the exit code of the run (and of the held terminal) becomes 78, whatever the child returned.
- The trampoline (`🏛️sealed/🚦️trampoline/🟦️.ts`) tells the door about a fallback through `SEMIO_SEALED_FALLBACK` (`🏛️sealed/🥀️fallback/🟦️.ts`: digest, promoted time, blocking rows from `blocked.json` of the door and the failed kernel; also set for `drifted-served`). The variable is stripped from the inherited environment first.
- Verdict lines: for `test-file` the parent pipes the child's output, forwards it live and holds back the lines that state a pass count or a passed file (`snapshotStaleHoldV1`). They are printed only when the judgement is `valid`; on `void` they are dropped, so neither the first nor the last line of a stale run says passed.

## Files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🚫️stale-verdict/🟦️.ts` (new)
- `.../📸️snapshot/🚫️stale-verdict/🧬️schema/🔣️.json` (new)
- `.../📸️snapshot/🚫️stale-verdict/🧪️tests/🔣️.json` (language-agnostic fixture) and `🟦️.ts` (test, validated with Ajv)
- `.../🏛️sealed/🥀️fallback/🟦️.ts` (new) and `🧪️tests/🟦️.ts`
- `.../📸️snapshot/🟦️.ts`, `.../📸️snapshot/📖️texts/🔣️.json`, `.../🏛️sealed/🚦️trampoline/🟦️.ts` (edited)

## Fixture cases

1. Identical closure: verdict reported (no stale).
2. Identical closure although the implementation fell back: verdict reported.
3. Changed closure, no fallback: `stale`, exit 78, no pass.
4. Changed closure and failed promotion: `stale`, blocker path and snapshot age named.
5. Undeclared operation (`run`): unchanged behaviour.

## Valid run ids

- `20261215T143118188Z-21804-7fx5dp`: log shows the implementation fallback (snapshot 27f8a6e73f06, blocked by custody replay imports), but the result says all 403 used files are unchanged on the live tree, so the 4 pass verdict is valid under the rule.
- `20261215T151504071Z-89813-ahqlc7`: stale-verdict test, 7 pass, 0 fail (a first run `20261215T151248828Z-86321-m0z0s7` failed on the German text containing the word for passed; the text now says `kein Urteil` / `no verdict`).
- `20261215T151426956Z-88981-h0ngbm`: fallback wire test, 2 pass, 0 fail.

Both ran serially, none is a stale-fallback run (no `Running the sealed snapshot` in their logs), and all used files were unchanged on the live tree.

# Sealed transient blocks / Sealierte transiente Blockaden

## English

Incident (Dec 8): the sealed check of `🏗️build/⌨️command/🧰️utility/🟦️.ts` failed because instrumented code appended to a log in a missing folder outside the tree (runtime ENOENT). The block was recorded as tree-bound with a runtime stack frame as its "parse location" (`utility/🟦️.ts:55:3` in a 22-line file). After the folder was recreated the tree had not drifted, so the block held until `blocked.json` was deleted by hand (about 40 minutes for every agent).

Changes (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/`):

- `📤️promotion/🟦️.ts`: `sealedFailureKindV1(output)` classifies a child failure: `tree` only for parse, transpile and resolve errors (a pure function of the bytes); everything else (errno codes such as ENOENT/EACCES/EMFILE, runtime errors, empty output, signals, timeouts, spawn errors) is `environment`, and an errno code wins over wording. Canary and self-check children now set `transient` from it (the self-check previously never did).
- `rowOfLoadFailureV1`: a source place is reported only for a `tree` failure and only if the line exists in that file; otherwise the row is `(load)` with the first error line. A runtime frame is never reported as a place of the entry.
- `🟦️.ts`: new `sealedBlockHoldsV1` (single rule for promotion and trampoline) and policy field `blockedExplicitRecheckMilliseconds` (15000, schema updated). Rules: a drifted tree never holds; a transient block holds for `blockedRetryMilliseconds` and never for an explicit `SEMIO_REPO_SEAL=promote`; a tree-bound block holds until drift, but an explicit promote re-checks it once older than the explicit bound; a block without tree holds for the retry bound.
- `🚦️trampoline/🟦️.ts`: both `blocked` readers use `sealedBlockHoldsV1`, so a transient or expired block no longer suppresses promotion.
- Tests (`🧪️tests/🗂️store/🟦️.ts`, language-agnostic corpus `🧪️tests/🧭️failure-kinds/🔣️.json`): environmental failure is not cached as tree-bound, a parse error is, explicit promote re-checks (transient at once, tree-bound after the bound), runtime frame is not reported as location, canary transience. The old transient test was updated: a transient block is now retried after the retry bound, not on every command.

Verification: `repo test-file` routed fine. store (20), verification (21), partition, interleavings, processes pass. Two failures are unrelated and caused by concurrent edits of others: `🧪️tests/🚦️trampoline` expects the literal "Captured door requires its declared role" in `🚪️entry/🟦️.ts` (the text moved to `📖️texts`), and `📍️establish/🧪️tests` expects a `🦀️cargo` kernel key. Not touched.

## Deutsch

Vorfall (8. Dez.): Die versiegelte Prüfung des Einstiegs `🏗️build/⌨️command/🧰️utility/🟦️.ts` schlug fehl, weil instrumentierter Code in ein Protokoll in einem fehlenden Ordner außerhalb des Baums schrieb (Laufzeit-ENOENT). Die Blockade wurde als baumgebunden gespeichert, mit einem Laufzeit-Stackframe als "Parse-Stelle". Nach dem Neuanlegen des Ordners war der Baum nicht abgewichen, die Blockade hielt bis zum manuellen Löschen von `blocked.json` (etwa 40 Minuten für jeden Agenten).

Änderungen: siehe oben. Kurz: Fehler werden nach Ursache klassifiziert (`tree` nur für Parse-, Transpile- und Auflösungsfehler, sonst `environment`/transient); transiente Blockaden gelten höchstens `blockedRetryMilliseconds` und nie für ein explizites `SEMIO_REPO_SEAL=promote`; baumgebundene Blockaden prüft ein explizites Promote erneut, sobald sie älter als `blockedExplicitRecheckMilliseconds` sind; Zeilen nennen nie einen Laufzeit-Frame als Stelle des Einstiegs. Regressionstests in `🧪️tests/🗂️store/🟦️.ts` und im sprachunabhängigen Korpus `🧪️tests/🧭️failure-kinds/🔣️.json`.

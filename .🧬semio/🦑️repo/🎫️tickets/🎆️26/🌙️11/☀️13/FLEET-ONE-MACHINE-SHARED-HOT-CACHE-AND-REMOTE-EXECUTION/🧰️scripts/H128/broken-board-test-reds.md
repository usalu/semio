# Proposal H128: test-file reds on the continuous broken board

Basis: H114's board (`B/💥️broken`, `origins/<origin>/broken.json`, `repo fleet status --section broken`). It is not landed yet, so nothing is staged against it; this is the interface it needs.

1. New row kind `test` (`BrokenKindV1` gains `"test"`), unit id `test:<checkout-relative file>`, `firstError` = first `(fail)` name plus the first `error:` line and its `file:line` from the stack, `lastEditor` from the journal events of the test file or of the file its stack names.
2. Three feeds, cheapest first:
   - Free feed: every `repo test-file` result (local or the worker's, already a structured `TestFileResultV1`) is appended by the runner to a per-origin ledger `origins/<origin>/test-results.json` (atomic write, newest 4096 files). The sweep turns a failed row into `broken`, a later passed row into `ok`.
   - Edit feed: a changed test file (journal event) is a dirty key `file:<path>` like a TypeScript file; the shard owner (same sha256 owner function as the TypeScript units) runs `repo test-file --json <file>` on the idle machine. Importers are not re-run (too many); the TypeScript typecheck already names broken importers.
   - Census feed: `T/🧰️scripts/H128/offload-census.ts` (this lane) is the cold-start and weekly full sweep: every test file through the real runner on idle workers only, never locally; resumable, one JSON row per file. It becomes `repo test-file --census` once the board lands.
3. Known reds must not drown new ones: a checked-in `red-baseline` (`file`, `class`, `since`, `owner`) lists accepted reds; the board shows `broken` rows not in the baseline as NEW and baseline rows as KNOWN, and `repo land check` refuses a landing whose own test files are NEW reds.
4. Cost control: a test row is checked at most once per quiet window and per revision (`cut`); timeouts count as `unknown`, never `broken`, so a loaded host cannot paint the board red.

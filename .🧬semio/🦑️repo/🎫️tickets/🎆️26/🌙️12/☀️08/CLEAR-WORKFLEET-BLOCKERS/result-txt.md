# Lane TXT: texts law test green (12/11)

## Done
- `build.warden` de text: was identical to en; now `Wächter {definition}: {String}` (placeholders unchanged).
- `nativeBuild.namespace-path-unowned`: grepped TS, mjs, Rust and JSON across the framework tree for the key, its hyphen/camel/snake variants and `-unowned` fragments. No code uses it (no literal, no computed key). Deleted from `🧰️framework/🔨️modules/🏃️process/📖️texts/🔣️.json`.
- Found a third failing key while running the law: `capture.entry-command-violation` is never emitted (the captured entry validator in `owned-execution/📥️capture/🚪️entry/🟦️.ts` throws other keys). Deleted from the same json.
- Found a fourth failure: the law's `refuseProcessV1` regex listed categories without `consent` and `unserved`, although `RepoErrorCodeV1` (`🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts`) includes both and `🎛️owned-execution/🔐️consent-stall/🟦️.ts` uses `"consent"`. Added both to the category alternation in `🔨️modules/🏃️process/📖️texts/🧪️tests/🟦️.ts`.

## Verified-by
- `repo test-file` (language en, lane TXT) on `🔨️modules/🏃️process/📖️texts/🧪️tests/🟦️.ts`: passed, 3 pass / 0 fail, 1254 expect calls (run 20261211T213605315Z-14140-7q2zvt).

## Not done
- Not run in `de`. No installed binary involved; no install needed for these texts/test edits.
- The `🔣️.json` change was not promoted to the sealed snapshot at the time of the run (the runner noted it); it is picked up on the next landing or promote.

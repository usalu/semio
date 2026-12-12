# Result CLO (12/11 21:5x): closures and test-layout reds, notice.rs compile

## Done
- No stale-copy reverts found (git diff HEAD on the areas showed only intended peer edits).
- test-layout: the private-repository fixture was bound to `repository.root` while `projectInputs` ran against the real checkout, so `cargoLockInput` hit "Graph fixture workspace identity required". The test now runs the loop inside `withBuildGraphProjectSourceV1(repository.root, repoRoot, ...)` (the existing projection that maps the source root onto the original workspace). The public entry `📦️packages/🟦️typescript/🏗️build/📥️inputs/💾️storage/🟨️.{mjs,d.mts}` re-exports it explicitly.
- closures tests: (1) schema `Fixture.groups` enum lacked `member-indexed-pack`, `member-unlisted-pack`, `member-unindexed-group` (used by cases.json) - added; (2) the isolated busy-reader/busy-writer rejection regex expected "accepted readers" but the refusal is now the catalog key `...accepted-readers-or-writers` - regex is `accepted[ -]readers`; (3) worker source no longer holds the English literal, it holds catalog key `storage.explicit-terminal-closure-frame-required` - assertion updated. The wire-failure message (en) still matches.
- notice.rs `waitingBudget` change compiles.

## Verified-by
- test-layout: 85 pass, 0 fail.
- closures tests (single file): 27 pass, 0 fail (1174 s under host load ~57; one earlier attempt hit the 799 s deadline from load only).
- `repo cargo ... test -p semio-framework-capacity-run-admission --lib notice`: compiles; 3 of 4 pass.

## Not done
- Rust `notice::tests::the_wait_line_of_the_logged_gate_adds_up_with_the_charge_...` and its TS twin (`host-capacity/🧪️tests/🪨️unit-peak/🟦️.ts`, "the gate log") fail identically: fixture `🧫️fixtures.json` gateLog.uncapped (command-993 admits; line without lane term) predates the in-flight light-lane reservation (decision/🛤️light-lane, peers editing now: 1792 MB lane term, 5101 charged, command-993 waits). Twins agree; the fixture needs the light-lane owner to restate uncapped idle/busy/lines.

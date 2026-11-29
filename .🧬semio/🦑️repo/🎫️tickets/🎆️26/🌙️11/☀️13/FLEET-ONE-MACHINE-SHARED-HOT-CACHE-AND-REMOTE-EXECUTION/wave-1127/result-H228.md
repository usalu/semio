NOT READY: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H228/stage-1 (independent; rules instead of rows; typecheck NOT run, the window never got a worker and no further window may start; runner law test rerun on the rule-based law pending, see Proof)
READY (typecheck by the train's gate): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H228/stage-H205 (copy of SP/H205/stage with `after: ["s2"]`, files identical) -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H228/stage-H92 (copy of H212/stage-H92, `after: ["stage"]`) -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H228/stage-2 (copy, `after: ["h92-affected"]`); all after SP/H203/s2 (READY of H223). Evidence: bases verified against live at 08:00 with T/🧰️scripts/H228/chain-drift.py (no drift; chained files equal the earlier stage's output); land typecheck of H205+H92+stage-2 PASSED on g1-m15 (H212 tcE, budget table restored identical) and its file sweeps of H212 chain23 are H212's; the cumulative typecheck including s2 and stage-1 was NOT run (coordinator ban of 08:32 on typecheck windows). Trial merge: stage-1 merged over s2+H205+H92+stage-2 with git merge-file: 0 conflicts (T/🧰️scripts/H228/merge-over.py), so stage-1 lands anywhere, `--rebase` for the second one.

# Result H228 (11/29): declared test runner by rules, chain refresh

SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad ; T = .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION ; scripts T/🧰️scripts/H228 ; raw output T/wave-1127/🗑️generated/H228 (delete when landed).

## Design (stage-1): no table row per file
The 1308-path row table is gone. A pure function derives runner, environment and needs of ANY test file from its path and four facts read from the file itself: the runner its source imports (bun-test, vitest, none, both), who owns it (a suite table routes it, a declared Vitest config includes it, nobody), what the source of an unowned Vitest file needs (browser, dom, plain) and its place in the tree. A new test file needs no edit anywhere. Tables lost their runner/environment fields (the rule `suite-table` carries it). The Vitest owner now carries the environment of its config (read from the loaded config: browser provider, jsdom/happy-dom, else node).

| rule | runner / environment | when |
|---|---|---|
| suite-table | bun-test / node | JS/TS, owner table, imports bun-test or nothing |
| bun-test | bun-test / node | JS/TS, imports bun-test, owner config or nobody, outside tickets |
| vitest-config | vitest / the config's | JS/TS, imports vitest, owner config, outside tickets |
| vitest-unowned-browser / -dom / -node | vitest / browser, dom, node | imports vitest, owner nobody, source says browser / dom / plain; node runs under Bun, dom and browser are refused (runner.vitest-unowned) |
| tickets | bun-test / node | JS/TS under .🧬semio/🦑️repo/🎫️tickets (any imports, any owner): proof overlays and ticket tests keep working |
| cargo-test | cargo-test / native | .rs; selection by the nearest Cargo.toml |
| go-test | go-test / native | .go; selection by the nearest go.mod |
No rule matches (no runner import outside tickets, both runners, vitest in a table) -> typed bilingual refusal runner.undeclared (names file, policy, imports, owner). Source reading of an unowned Vitest file: browser/dom patterns, else DOM-only globals in code with comments, strings and typeof guards removed (policy `sources`; `const document=...` or the word in prose is not a DOM). 33 exceptions (environment only, file named): 12 unowned files the rule calls dom that H191 decided node (they run under Bun), 21 the rule calls node that H191 decided dom; every other decision of the 332 ambiguous ones is a rule outcome. Laws: every test file of the checkout resolves to exactly one rule whoever owns it (unowned, config node, config dom), no exception is stale (exists, is a test file, really deviates, names an environment of its runner), TS and the independent Python oracle (T-stage `🧭️runner/🧪️tests/🐍️oracle`, commands resolution, source, tree, imports, cargo, go, counts) agree on the whole tree, every Rust/Go test file has a manifest selection. Also: the bun import patterns now know `import * as x from "bun:test"` (the fixtures use it; the main test no longer needs a fixture policy). Python reading of the live tree (outside the stage tests): 19804 test files, every one resolves to exactly one rule.

Files (14): policy, schema, texts, 🟦️.ts, 🏃️run unchanged from H212 except via tests, 🧪️vitest/🟦️.ts (environment of the config), 🧭️runner (module, law test, oracle, corpus), main test, needs/remote/suite-remote tests as before. Not staged: any product file outside test-file.

## Proof (worker = production remote port through the fleet gate, one file per call, real layout of the stage)
| file | where | result |
|---|---|---|
| runner law test, rule-based first version | g1-m03 | 7 pass, whole-tree law fails: the Vitest config loader refuses a config inside the land overlay; law rewritten to need no config loading (all three owner hypotheses) |
| main test | g1-m15 | 27/1: the suite-table routes test read empty sources; fixed (source text given), rerun pending |
| needs, remote, store-full, tool-binding, suite-remote | workers | all pass |
| runner law test and main test after the fixes | queued (chain3 waits for a slot) | pending at hand-over |
| Rust and Go lanes through `repo test-file` envelope | queued (chain4) | native.txt pending; never ran so far |
| land typecheck window of stage-1 | no worker (no-idle-machine, fleet-store-full, 8 attempts) | NOT RUN; table restored identical (cmp); mutex removed |

## What is not covered
- Typecheck of stage-1 (and the cumulative final state); by the 08:32 rule hand it to the train's gate.
- The law test cannot load Vitest configs in a land overlay, so config ownership is not exercised there (the main test exercises the real loader).
- The rule for unowned Vitest dom detection is heuristic (33 exceptions today); an exception file that is renamed turns the law red with its name.

## Handover (retired 08:50, context)
- Running, mine, only worker calls (no window, no table edit): chain3 (T/🧰️scripts/H228/chain3.sh, pid in G/chain3.pid): the runner law test and the main test of stage-1 after the fixes, result rows in G/sweep-S1b.tsv (exit 0 = pass; r-<id>.json has the failures), and chain4 (pid in G/chain4.pid): Rust and Go lanes, G/native.txt (\`"kind":"unavailable","reason":"no-idle-machine"\` until a worker answers; a verdict with \`passed\` is the proof). Both retry for up to ~1 hour while all four proof slots are taken. Do not duplicate them. If the shells died with the session, rerun \`zsh T/🧰️scripts/H228/sweep.sh stage-1 G/tests-1b.txt S1b\` and \`zsh T/🧰️scripts/H228/chain4.sh\` (cwd = checkout).
- Next: (1) read G/sweep-S1b.tsv; a red runner-law file: read failures[].detail of its r-<id>.json; the law no longer loads Vitest configs, so the earlier overlay fault is gone; (2) if both pass, stage-1 is READY except for its typecheck: hand it over as \`READY (typecheck by the train's gate)\` (08:32 rule) or build an overlay typecheck as in T/🧰️scripts/H220/real-typecheck.ts; (3) delete G (T/wave-1127/🗑️generated/H228) and the proof folders when landed.
- Land order: SP/H203/s2 -> SP/H228/stage-H205 -> SP/H228/stage-H92 -> SP/H228/stage-2; SP/H228/stage-1 independent (merge clean with all of them; the second of stage-1 and H92/stage-2/s2 needs \`--rebase\`: they share the test-file policy, schema, texts and 🟦️.ts).

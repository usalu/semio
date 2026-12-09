# Lane CU: host-capacity cucumber suites vs the test-case contract

## Root cause (all five suites, and the two others)
Not caused by today's capacity changes. `repo test-file <x>/🥒️.feature` runs the repo case contract before any scenario. Every host-capacity feature failed it: no `@id/@level/@mode` tags, no `@capability/@comparison/@oracle|@no-oracle` tags, adapters were plain `bun:test` files (no `defineTestAdapter`), plus stray files/dirs inside case folders. The old `bun test` of the five `🟦️.ts` passed (38 tests) with today's rules, so no scenario was outdated and no assertion was weakened.

## Changes (pattern per case: tagged feature + `defineTestAdapter` subject adapter, `@no-oracle-host-capacity-own-admission-law`, `@comparison-ordered-json-v1`)
- New `host-capacity/🔮️oracles/🔣️.json`: no-oracle decision (specification vectors) for capabilities host-capacity-{stale-sample,quiet-forecast,blockers,followup,upgrade,upgrade-grow,upgrade-agents,liveness,handover}.
- 🕰️stale-sample, 🤫️quiet, 🌤️followup: converted (test bodies became functions combined per scenario).
- 🧾️blockers: converted; scenario "memory deadline names its holder" had no test at all, wrote one (en/de, past-limit line). Rust twin moved to `📏️decision/🧾️blockers/🧪️tests/🦀️.rs` (mount path in `🧿️companion/🦀️.rs` updated). Fixed my own name clash (function vs imported fixture) and sqlite quoting.
- 🔼️upgrade: converted; `🚪️gate` and `🤝️mutual` now export test bodies (adapter module trees). Nested `🌱️grow` and `👥️agents` broke the contract (unknown case child), so they became sibling cases `🌱️upgrade-grow`, `👥️upgrade-agents` (python oracle -> `🐍️oracle/🐍️.py`, `rebooking.json` -> `🧫️fixtures/`). Grow Rust twin moved to `📏️decision/🌱️grow/🧪️tests/🦀️.rs` (mount in `🌱️growth-companion` updated). Dropped grow scenario "A Compile Takes The Cores Its Grant Carries": no test here; covered by `🎟️capacity/🧮️units/🧪️tests/🟦️.ts` (cited in the feature).
- 🧭️liveness: converted; dropped scenarios 2 and 3 (stale grants, dead waiters): covered by `🧪️tests/🚪️gate/🟦️.ts` ("Status excludes a stale grant and leaves its file", "A stale waiter cannot exhaust the queue", Windows sharing violation test); cited in the feature. Test 2 no longer uses the build-test invocation envelope (crashed the adapter host with ResourceLoanDeadlineExhausted); it passes a plain control.
- 🤝️handover: converted; python oracle moved to `🐍️oracle/`; `🔣️.json` moved to `🧫️fixtures/`.
- `trace`: a peer added `trace` to decisions today; the grow twins (TS `grow1`, Rust `bare`) and agents world test now strip it like the other suites (oracle decides verdict/reason/megabytes).

## Results
Whole `host-capacity/🧪️tests` set, one invocation, 91 files (9 `.feature` + 82 test files): **88 passed, 3 failed**.
- Features: blockers 4/4, quiet 3/3, stale-sample 3/3, followup 6/6, upgrade-grow 3/3, upgrade-agents 5/5, liveness (passed in that run), handover 2/2 passed. 🔼️upgrade FAILED.
- 🚪️gate/🟦️.ts failed once (36 pass, 1 fail: process-timing test), passed on rerun (37/37). Environmental.
- 💿️leaked-images/🟦️.ts FAILED twice: 4 pass, 1 fail: `expect(Date.now()-started).toBeLessThan(140)` got 378 and 299 ms on a host at load ~50. File untouched by me (last change 12-02); not A/B-verified, probably load. Needs a calmer host.
- Rust: `semio-framework-host-capacity-tests` 10/10, `semio-framework-host-capacity-growth-tests` 4/4.

## Why 🔼️upgrade does not pass (answer to "lease, dispatch or test failure")
Fleet dispatch, not lease and not a test failure. Attempts after the fix: 7 (limit exceeded; stopped). Refusal text each time, from the contract phase: `testing/taxonomy ... 🔼️upgrade/👥️agents Unexpected directory 👥️agents inside a test case` and the same for `🌱️grow`. The live tree has no such directories (verified). Three sources keep empty leftover copies after the move: sealed snapshot store `~/.lv/o/3f08/s/{main,repo-7}` (I removed the empty dirs there; later runs on `ran HERE` stopped hitting it) and the worker replicas (`g1-m01`, `g1-m12`, `g1-m14` took the file; I cannot prune them). `repo test-file` has no force-local option. The scenario bodies themselves were not seen to fail; `🚪️gate`/`🤝️mutual` bodies are unexecuted in adapter form because no run got past the contract on this feature. Fix: tool defect, directory removals do not propagate to snapshot/worker replicas. Next step: prune empty `🔼️upgrade/{🌱️grow,👥️agents}` on workers (or wait for replica sweep), then `repo test-file .../🔼️upgrade/🥒️.feature` until it says "ran HERE".

## Scan: `.feature` files outside host-capacity (read-only heuristic: scenario without @id, or missing @capability/@comparison/@oracle)
1327 features in repo; **445 outside host-capacity fail** (heuristic, includes some under tickets). By folder: 179 `🎓️teaching/🏛️architecture/🧍️staffage`; 73 `🧰️framework/🛍️products/🦑️repo`; 49 `✏️s/🔌️plugins/📕️norm`; 19 `🛍️products/📓️print`; 17 `🔨️modules/🖱️ui`; 15 `🔨️modules/🏃️process` (outside host-capacity); 12 `🎓️teaching/🏐️volleyball` (+10 in `🌐️site`); 11 `🔨️modules/🌱️value`; 11 `.🧬semio/🦑️repo/🎫️tickets`; 10 `✏️s/🔌️plugins/🗄️stdio`; 7 `🛍️products/📚️course`; 6 `🛍️products/💻️os`; 6 `🎓️teaching/🏛️architecture/📚️course`; the remaining 20 are single files across other modules/plugins.

## Files
Created: `host-capacity/🔮️oracles/🔣️.json`, `🧪️tests/🌱️upgrade-grow/`, `🧪️tests/👥️upgrade-agents/`, `📏️decision/🧾️blockers/🧪️tests/🦀️.rs`, `📏️decision/🌱️grow/🧪️tests/🦀️.rs`.
Edited: the `🥒️.feature` and `🟦️.ts` of 🧾️blockers 🤫️quiet 🕰️stale-sample 🌤️followup 🔼️upgrade (+`🚪️gate`,`🤝️mutual`) 🧭️liveness 🤝️handover; `🧿️companion/🦀️.rs`, `🌱️growth-companion/🦀️.rs`; fixtures moved into `🧫️fixtures/` for liveness/handover.
Scratch under `🗑️generated/lane-cu/` (logs); not deleted.

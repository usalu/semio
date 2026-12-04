ready to land: /Users/ueli/semio-wave-sp/1203/SR1/stage (SR1b; rebased on live after K1e; queue line 1, after K1e)

# SR1: a revision reader pins the implementation it loaded, by construction

## Cause
`captureBoundedSourceRevisionV1` / `observeCurrentSourceRevisionV1` ran `current()` before and after every read. Unless `implementationPinnedV1()`, it re-hashed the reader's own module and schema against the digest taken at load and threw `Stale loaded Source revision reader; restart required`. A gate process that was not inside a pin (the caching suites test, the unit-cache jobserver test) died whenever a peer touched the reader source. Because the reader's code and policy live in memory, the check protected nothing.

## Change
- `📥️inputs/🔏️revision/🟨️.mjs`: removed the own-file snapshot (`ownPath`, `loaded`, `loadedSchema`, `ownRow`, `ownTrusted`, `ownUnchanged`, `unchanged`, `current`). The reader holds no reference to its files after load, so no on-disk edit can invalidate a read. No restart error path remains; no compat layer.
- Churn classifier table (`🔁️churn/🧬️schema/🧾️refusals.json`): row of the removed text deleted. Classifier fixtures that used the text as a sample (refusals json/ts, format-stamps tests, implementation-edit json/ts, door capacity-restart fixture and test, bazel and nx failure-tail fixtures) now use the still-live `Stale loaded exact Source reader; restart required` (hand-edited).
- Schema first: `🧬️schema/🔣️.json` gains `LoadedImageCase` and `LoadedImageFixture` (en/de description).
- Tests: new `🧪️tests/🔒️loaded-image` (fixture + Python model `🐍️.py` with hashlib + real reader). 14 scenarios (module/schema x append/shorten/same-size/remove/touch, pinned and unpinned) plus a real in-flight test: a child process reads a 3 MiB file 300 times while the parent appends, shortens, flips, touches and removes the module and schema; every read completes with the exact digest, 0 errors. Old `🧓️stale-reader` test deleted. `own-stamp`, main revision test (pin laws, no more AST guard), `captured-image` (a bundle without images now refuses at its first read, not at load), implementation-edit (real-process law: an unpinned command now also finishes in place) rewritten by hand.

## Proof (overlay ~/.l/3f08/boot-SR1, nice 10, `repo test-file`)
- Red on the base reader: 8 of 17 new tests fail; green with the change (17/17).
- Passed: loaded-image 17, own-stamp 2, pinned-edits 5, received-pin 3, captured-image 4, current 2, revision main 8, format-stamps 17, implementation-edit 10, bazel failure-tail 5, nx failure-tail 11, door 14.
- Stage-restricted `repo typecheck --local --no-importers` on 6 touched ts/mjs files: passed.
- `🔁️churn/🧪️tests/🧾️refusals`: 3 of 7 fail identically on the live tree (native-build sites with undeclared rows, peer drift), unrelated.

## Not done (follow-up, same family, not the thrower of the TO2 reds)
Sibling `requireCurrent*` guards still throw their own `...; restart required` when unpinned and their data file drifted: exact Source reader (`🧮️digest/📥️read`), data load (`📋️data/📥️load`), Rust descriptor read/publication/selection and receipt, graph closure/consumer/publication stale, Store/reservation, inventory reuse, observation. They compare policy or inventory files consumed at load, not the reader's own code. Each needs its own pin-by-digest conversion (N1 did observation).


## SR1b (21:xx): the 3 reds of the touched refusals test fixed at the root
The class table had drifted from peer edits: 16 concurrent-edit throws at undeclared files and two declared messages that moved. Declared each in its class (`🔁️churn/🧬️schema/🧾️refusals.json`), moved `Admitted source digests disagree` to `📎️retained`, moved the graph publication stale text to its constant site `📸️snapshot/🔄️fresh` with marker `GRAPH_PUBLICATION_STALE_MESSAGE_V1`, and gave the law test a 60 s ceiling (it takes 4-12 s under load, default 5 s). Refusals test 7/7 green. Rebased `🟨️.mjs` onto live (a peer added `pinnedAnswerV1`), took live `captured-image` test (peer already adapted it). All other touched tests re-run green (loaded-image 17, own-stamp, pinned-edits, received-pin, captured-image, current, revision main, format-stamps 17, implementation-edit 10, failure-tails, door). Re-typecheck of the refusals test was cancelled by host swap; its only change is a trailing timeout argument.

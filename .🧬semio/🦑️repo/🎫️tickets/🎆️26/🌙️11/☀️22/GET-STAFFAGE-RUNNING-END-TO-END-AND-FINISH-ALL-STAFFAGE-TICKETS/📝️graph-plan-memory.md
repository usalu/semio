# Why a small test-file books a 4.4 to 5.1 GB graph plan (2026-12-15, sonnet-infra)

Read-only analysis from the host logs (`.cache/f/host-log/host-*.log`) and the code; nothing measured fresh (the queues are paused so the site proof gets the memory). Facts first, then what dominates, then a scoped-plan proposal.

## Facts from the logs

- The plan that starved asked 4468 MB. Another one in the same log: `admitted graph-plan with 1716 of 4989 MB ... reservation grown from 1716 MB to 4989 MB after 0s`.
- What those plans really held: `graph: plan answered, managed 134 / 512 / 878 / 932 / 752 MB, resident 175 / 1049 / 1849 / 1962 / 1349 MB`. The booking is 2.5 to 28 times the resident memory the same plans end with.
- The memory is spent in per-owner fact discovery: `[graph-owner-heavy]` lines name `@semio-tech/framework-rs` (55 to 76k prior rows), `@semio-tech/framework` (72k), `framework-os` (56k), `s-dev-composition` (74k), each walked in a child limited to 4096 MB, and the reader reports `scanning the owners (76378 distinct source observations) (17216 verified memo rows) (0 memoized, 0 discovered)` before it starts.
- The tool is the semio graph, not Nx: no Nx process appears in the plan path of these logs.

## What dominates

1. Booking, not use. `slice-pool/🟨️.mjs` books `learnedPeak(scope, kind) * measuredBookingBasisPoints (11500)`; the learned peak is the tree peak of the worst earlier read of that scope (`entry.treePeakMegabytes`, children included), i.e. the 4096 MB limit of a heavy owner child, not what a plan answer holds. For a read without a measured scope of its own it falls back to the workspace history.
2. Eager growth. The grant is admitted at the 2048 MB minimum and grown to the whole learned peak at once (`after 0s`), so the plan holds and queues for its worst case from the first second, although most plans never start a heavy child.
3. Owner closure, not file count. A `run` selection is `closure` of the root task (`buildInvocationGraphSelectionV1`); every owner on the task closure (framework, framework-rs, ...) must have facts, however few files the test touches. Only `run`, `inputs`, `run-many --projects`, `exec` and `show` get a narrowed selection; every other command asks `{kind:"all"}` (`🕸️graph/🚪️admission/🟦️.ts:340`), the whole workspace.
4. Heavy rows are decided by prior row count (`heavyRows`), not by staleness: an owner whose facts verified from the memo still counts its 55 to 76k rows as heavy and is booked as a 4096 MB child.

## Proposal (scoped plan), test first

- A. Book what the plan needs now: admit at the learned median resident peak of the scope (about 2 GB here), grow in place only when an owner turns out stale and a heavy child is really started (the grant already has `grow`/`shrink`). Test: a fixture of owner rows with all owners memo-verified must keep the booking at the minimum and never grow; a fixture with one stale heavy owner must grow by exactly one child.
- B. Decide heavy by stale rows, not by prior rows: an owner whose observations verified skips the discovery walk entirely (0 rows to walk), so it books nothing. Test: oracle in Python counting stale owners of a fixture; the plan must start exactly that many children.
- C. Give every command that has a task or project argument a narrowed selection (`test-file`, `land`, `inputs`-like readers) instead of `{kind:"all"}`; the selection kind is then the memory scope key, so its measured peak is its own.
- D. Learn `resident` peaks, not tree-limit peaks, for the booking; keep the tree peak only as the child limit.

## What I did not do

No code change yet: A and B touch the slice pool and the loader that a peer is editing (`👷️slice-pool`, `📥️load`), and they need a measured fixture to be test-first. First step when the queues run again: run one scoped plan under the gate with `--memory` logging and record per owner child peaks to fill the fixture.

## Correction after reading the code for the implementation (same day)

Three of the four steps rest on premises the code does not support; I did not implement them, to avoid a change that is wrong or that reintroduces a known failure.

- B (decide heavy by stale rows) is already how it works. `discoverOwnerOrderedV1` (`🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/🟨️.mjs`) runs only for an owner whose facts are NOT answered from the memo; `priorRows >= heavyRows` merely chooses the 4096 MB child over the parent for an owner that really has to be discovered again. A memo-verified owner books nothing.
- A (admit lean, grow on demand) and D (book resident, not tree peak) contradict the measured floor on purpose: `sliceMeasuredFloorV1` states that "a worker measured at 4490 MB is not admitted again at 1838 MB" (a plan below its measured need was cancelled at its limit), and the learned peak is the real tree peak (the child walking 55 to 76k rows is really that big). `plan answered ... resident 1.9 GB` is the memory AFTER the walk, not the peak. So the booking is not 2.5 to 28 times over; it follows the true transient peak, and eager growth is the answer to that.
- C (narrow selection) does not apply to the starving plan: `assets:build` is a `run`, whose selection is already the closure of its task.

What the logs do support: the walks are rediscoveries. Every plan that starved logged `0 memoized, 0 discovered` and then `[graph-owner-heavy]` for `framework`, `framework-rs`, `framework-os` and `s-dev-composition` with `rows` close to `priorRows`, i.e. the whole owner is observed again. With 50+ machines and peers editing `🧰️framework` continuously, any change to one of an owner's 55 to 76k observed inputs makes the whole owner stale, so a 7-file test pays the full owner walk of the framework every time.

The change that can reduce the peak is therefore incremental owner re-observation: re-observe only the observed source inputs that changed (the memo already holds per-input rows, `17216 verified memo rows`) and splice them into the owner's prior rows, so the walk child (and its booking) shrinks to the size of the change. First step, test first: a fixture owner with N prior rows and k changed inputs must discover k rows (Python oracle counting changed observations) and book by k. That is a change of the observation capture (`📥️load`, `observation.captureObservedSourceInputsV1`), not of the booking, and it needs the measured fixture of the next scoped plan to size the rows. Until that fixture exists no safe test can be written for the booking steps.

## Why "0 memoized" appears, and what the taken-memo is (2026-12-15)

- The counts are owner-level progress snapshots (`memoizedOwners`, `discoveredOwners` in `📥️load/🟦️.ts` `createGraphInventoryAwaitReportV1`), incremented only when an owner completes. `0 memoized, 0 discovered` is the state while the first owner is still being discovered. The same logs, counted over all progress lines, show the memo working for most owners: `55 memoized, 17 discovered (648 owners admitted)`, `67 memoized, 5 discovered`, `13 memoized, 5 discovered`. So there is no global invalidation (no whole-tree digest in the key, no missing memo). The cost is the few giant owners (55 to 76k rows) discovered whole when one of their inputs changed.
- `📦️project-nodes/♻️taken-memo` is an in-process memo per owner (key of the job plus the owner's rows), not per project node. There is no project-node granular memo to splice at. Splicing at node level needs a new per-node memo, with node key, node rows and node facts, inside the owner discovery (the farm already walks projects: `📦️project-nodes/🏊️project-farm`).
- Consequence: the planned "fix the invalidation" win does not exist. The lever stays per-node (or per-key) re-observation inside a giant owner, which needs a per-node derive port; `🪡️owner-splice` is its tested core.

## Where a per-node memo would sit (2026-12-15, read-only finding; nothing implemented)

- `📦️project-nodes/🏊️project-farm` is the farm of the project inference pass (take, look, adopt of project records per owner name). It is not the owner-fact discovery that the giants (`[graph-owner-heavy]`) run. The owner discovery children are `🔎️owner-discovery/🏭️farm` with the deriver `👷️deriver/🟨️.mjs`; its request is `{owner,targets,half,inputs,...}` and its answer is `{facts,rows}` for the whole owner. An owner already is the node: `ownerFactsMemoV1` (loader) and the taken memo both key per owner, and every source file already has a content-keyed analysis (`🗄️workspace-store`, `observedSourceAnalysisPairV1`).
- The 55 to 76k rows of a giant are the observations of the module-closure walks of its target scripts (`🧭️script-inputs/🟨️.mjs`: `createScriptInputCache`, `targetScriptSources`, `closures`, `compiledNames`, `providerWalksV1`, about 1300 lines). Key = file, children = its imports, fact = its content digest: exactly the `🪡️owner-splice` model. The splice point is therefore the closure walk (prior closure with edges kept next to the owner's memo), not the farm protocol; the farm protocol needs no change, because the child only returns what the walk produced.
- Needed for it (not done): (1) schema for a stored closure `{target,rows(key,fact),edges}` in the admission memo and owner checkpoint; (2) `targetScriptSources` takes an optional prior closure plus the stale set (from the existing `hold` collector) and calls `spliceOwnerRowsV1`, falling back to the full walk; (3) round-trip test (capture, store, reload, splice, oracle) using the existing `🪡️owner-splice` fixture plus a real two-file closure; (4) one measured plan, before and after (peak and time) through the capacity gate.
- No before/after measurement exists: nothing in the plan path was changed.

## Closure walk is already incremental (2026-12-15, read of `🧭️script-inputs/🟨️.mjs`; no code changed)

- `boundedScriptInputsV1` answers a closure through `closureGraphAnswerV1`: a persisted module graph (`🌳️closure-graph`, stored per machine under `.cache/f/`, nodes with edges, a witness and a digest). `closureGraphPassV1` follows stored edges, trusts every node whose witness still holds without visiting it (`storedTrustV1`), visits only the others, and saves the graph again. That is the splice of `🪡️owner-splice`, already live, including a digest per question and a fleet adoption path. A second closure memo with edges in the admission memo and owner checkpoint would duplicate it, so the four steps were not built.
- Heavy-owner log lines show the owner rediscovered with almost identical rows: `framework` 71803 -> 71833, `framework-rs` 76118 -> 76148 and 55543 -> 55543, `dsl-derive-rs` 270791 -> 270821. The roughly 30 extra rows are constant, so the rows are re-recorded whole while the closure itself is not re-walked from scratch. The remaining cost therefore sits in the other stages of `discoverBuildOwnerAdmissionFactsV1` (`declaration`, `catalog-targets`, `command-sources`, `native-closure`, `normalization`, `native-preparation`; hook `context.onOwnerDiscoveryPhase`) and in re-recording and verifying 55k to 270k rows, not in the walk.
- Next measurable step (needs a running plan through the gate): print the elapsed time and peak per phase of one giant owner via `onOwnerDiscoveryPhase` and book from that. The `🪡️owner-splice` core stays as the tested model for any stage found to be per-key.

ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H182/stage-1 (gate check pending (train); land order: no dependency on another stage, no other stage touches its two existing files; the new test imports the live `.nxignore`/cache policy and the live os Vite fixture; backlog-in-status and the publish hook are NOT in it, see Open; proof on a worker: see Proof)

# Result H182 (11/28): one watch-and-replication policy

Scripts: T/🧰️scripts/H182/ (`journal-census.py <hours>` area census of the store journal, `estimate.py` effect of the policy on the last 24 h). Stage generator for the fixture: SP/H182/gen/make-fixture.py.

## 1. Measurement (read-only; store journal /Users/Shared/semio-store/v1/origins/*/segments, 24 h up to 19:55, 55-60 k events, 1.5-1.85 GB)

What the replica ships is already narrow: the journal holds only paths the root `.gitignore`, the boundary and the path policy let through. Counts per area, last 24 h:

| area | events/h | MB/h | note |
|---|---|---|---|
| `.git/objects` (loose objects, shared allow-list) | 1324 | 1.4 | 53 % of all events; follows edits (peaks in the same hours as the proof-overlay bursts; one put makes about 1.3 objects: inferred, not separately proven) |
| ticket `🧰️scripts/<lane>/proof*` | 669 | 7.8 | 16 k events on 4590 paths (3.5 per path); lanes H172 (proof-tests 6.6 k), H167 4.3 k, H156 2.5 k |
| other source (✏️s, 🧰️framework, hub, teaching) | 177 | 10.0 | real work |
| ticket inputs and reports | 169 | 4.4 | |
| stage register `.cache/f/index*` | 142 | 0 | links and deletes of the git stage, published by the replica itself (protocol, not a scan) |
| ticket tool output (`*.txt/.log/.jsonl` outside `🧰️scripts`) | 35 | **53.4** | 828 events, 1282 MB = 69 % of all bytes; 9 file names; `l3dfill-run1.txt` alone 340 snapshots of 11.6 MB (877 MB), `l3dconv-run1.txt` 83 MB, `🗑️generated-gc-run*.txt` |
| ticket `🗑️generated`, `target`, `dist`, `.nx`, `node_modules`, `.cache` (except the register) | 0 | 0 | already never replicated (journal has none; 89 "generated" hits are source names like `🧹️ticket-generated/`) |
| nested git repositories | 0 | 0 | only below the ignored `.lake` today (find over the tree, pruned) |

Top ten event sources (events in 24 h): 1 `.git/objects` 31.8 k; 2 `H172/proof-tests` 6.6 k; 3 `H167/proof` 4.3 k; 4 `.cache/f/index` stage register 3.4 k; 5 `H156/proof` + `proof-live` 2.5 k; 6 ticket 11/22 (`GET-PUZZLE...`, logs and reports) 1.2 k; 7 `✏️s/🔌️plugins/📕️norm` 1.1 k; 8 `🧰️framework/🛍️products/🦑️repo` 0.7 k; 9 `🧰️framework/🛍️products/💻️os` 0.7 k; 10 `H172/proof` 0.6 k. By bytes the first is the tool log above, the next are reports (`.md` 29 MB) and `.json` 59 MB.

Event backlog: the journal count that `repo ./📜️script.ts status` shows ("N events behind") is journal events, not queue entries; the apply side already folds per path (`foldEventsV1`), so only publishing is not coalesced. m14's 23,503 are 16 h of burst events, not a path count.

Watchers and what they subscribe to (code read; none sampled with `sample`/`fs_usage`):
| consumer | roots | where its exclusion list lives |
|---|---|---|
| replica daemon | tiers: hints, hot set, dir sweep, file sweep, tree walk 84 s per pass (3.8 % of a core), git view 366 s (5 %); optional recursive `fs.watch` of the whole worktree as accelerator, ignored events filtered AFTER delivery by `ignoreWatchEventV1` | root `.gitignore` (compiled) + boundary `LocalOnlyPolicy` (schema) + `gitSharedV1` + path policy |
| Nx daemon workspace watcher (`semio-repo-watch` journal) | workspace root | `.nxignore` (anchored roots and `**/name/**`) + `📚️library/⚡️caching/🔣️policy.json` `generatedDirectories`, merged by `repositoryFilesystemJournalPolicyV1` |
| dev servers (Vite) | `node:fs` recursive watches of every top-level directory except the segments | `UNWATCHED_REPOSITORY_SEGMENTS` (10 names), mirrored by the fixture `🧑‍💻dev/🧪️tests/🧫️fixtures/👁️watch-policy.json` |
| continuous sweep (workspace cleanup, `🧼️workspace-cleanup/🏠️local-outputs`) | ticket output folders | `LOCAL_ONLY_POLICY_V1` (names, owner) |
| divergence verdict | `git status`-like view lines | H167 `viewScratchV1` (staged): its own regex for `<ticket>/🧰️scripts/<lane>/proof*/` |
So there are five declared lists (`.gitignore`, boundary schema, `.nxignore` plus cache policy, Vite constant plus fixture, H167 regex) plus a hard-coded Python oracle name list in the boundary tests. Drift seen: Vite does not list `.vite`, `target-*`, `bazel-out`, `test-results`, `temp`, `tmp`, `.test-scratch`; Nx does not list `🤖️generated`, `.vscode`. I did not change those values (the Vite list is pinned by an independent fixture).

## 2. The policy (stage-1)

`🧰️framework/🔨️modules/📁️filesystem/👁️watch-policy/`: schema `🧬️schema/🔣️.json` (closed class schema, the policy value as `definitions.Policy.const`, bilingual texts, backlog bound, churn window), `🟦️.ts` (classifier `classifyPathV1`, `consumerListV1`, `unwatchedSegmentsV1`, `divergenceExcludedV1`, `ticketToolOutputPathV1`, `backlogReportV1`, `backlogLinesV1`, `createChurnGateV1` with an injected clock), tests with a path-classification vector table `🧪️tests/🧫️fixtures/🔣️.json` (35 path rows, 2 backlog cases, 12 churn steps), `🧪️tests/🐍️.py` (independent standard-library oracle, runs and agrees on this machine: 35/2/12), and `🧪️tests/🟦️.ts`.
Classes (first match wins): stage-register (protocol), replica-state `.cache/f` (never), ticket-generated (never), ticket-proof-overlay (always, excluded from divergence), ticket-tool-output (never), ticket-input (inputs), vcs, build-cache, build-output, unignored-output, editor-and-registry, workspace-state, else source.
Edits of live files (staged copies, bases recorded): 
- boundary `🚧️boundary/🟦️.ts`: `localOnlyPathV1` also says true for ticket tool output (policy class), and the scan skips a directory that holds a `.git` entry whole (nested repositories are never walked; today a nested repo's files would be walked, only its `.git` was skipped). Local-only means the replica neither publishes, applies nor deletes it.
- Vite `source-freshness/🟦️.ts`: `UNWATCHED_REPOSITORY_SEGMENTS = unwatchedSegmentsV1("vite")`; derived set equals the former ten names exactly, so `repositorySourceWatchRoots` and the existing fixture test are unchanged.
Reversible by policy value: remove `"txt","log","jsonl"` from `ticketOutputExtensions` (empty list = no tool-output class; tested), remove a class name or consumer from `unwatched`.

Law tests (`🧪️tests/🟦️.ts`): the Nx effective list (live `.nxignore` + cache policy through `repositoryFilesystemJournalPolicyV1`) equals the derivation (23 names, root `.🧬semio`); the exported Vite segments equal the derivation and the independent fixture; the boundary local-only names and roots equal the classes ticket-generated and replica-state; every vector class decides `sharedV1` as declared (never: not shared, always: shared) with the live `.gitignore`; the live `.gitignore` ignores every never-replicated name below any folder; the third-party `ignore` matcher agrees with the classes on the names and on the ticket tool-output rule; real-tree scan test (tool output, `🗑️generated`, nested repo stay home; reports, scripts and proof overlays go).

### Proof for each excluded class (what the journal can and cannot show)
- build caches (`.cache`, `target`, `dist`, `.nx`, `node_modules`, ...): the journal has 0 events there in 24 h and the live `.gitignore` ignores every name (law test): no change, no consumer can have read them from a peer.
- ticket `🗑️generated`: already local-only (schema, live), 0 events; no change.
- stage register: NOT excluded. 3418 events on `.cache/f/index*` look like a cache path but are the replica's own stage events (the server's index); excluding `.cache` from the journal would stop the stage replicating. The policy marks it `protocol`.
- nested repositories: no event under any nested repo in 24 h; none exists outside `.lake`.
- ticket tool output (new): only class where bytes move. 9 distinct file names, each written by exactly one origin (no peer ever republished one), none under `🧰️scripts`. A consumer on another machine would have to read it by path from a shared script or report: the only scripts in tickets of the last weeks that name any of the nine files are in the writer's own ticket (run wrappers) or are generic names. This is inference from names and writers, not a trace of reads; the journal cannot show a read. Risk: a lane that writes a real input as `.txt`/`.log` outside `🧰️scripts` would stop sharing it; the repo rule says tool output goes to `🗑️generated`, and the policy value is one line to revert.
- proof overlays: kept replicating (workers need them), excluded from divergence verdicts and from dev-server watching (`.🧬semio` root is in the Vite and Nx lists).

## 3. Backlog health (decisions only)
`backlogReportV1` returns every origin over `backlog.maximumBehindEvents` (2000; m14 had 23,503, normal is under 100), worst first, plus the top 3 path classes of a journal tail; `backlogLinesV1` prints one bilingual (en/de) line per origin naming origin, bound and top source. `createChurnGateV1`: a path of a coalesced class publishes its first 4 changes per 30 s window at once, holds the rest and releases it once at the window end. Both are tested with injected clocks and the Python oracle.
NOT wired (see Open): `repo fleet status`, `repo doctor` and the publisher do not call them yet.

## 4. Estimated effect on the last 24 h (`estimate.py`, 60,403 events, 1848 MB)
- Tool-output class: 828 events and 1282 MB leave the journal: bytes 1848 MB to 558 MB (-70 %); each excluded save was also a blob copy to the group store and a re-materialisation on 14 workers.
- Churn gate (4 per 30 s): only 59 held windows because proof paths average 3.5 events; events 60,403 to 59,011 (-2.3 % in total). The gate is a safety net for a runaway rewriter, not the main lever.
- The main event cost, `.git/objects` (31.8 k, 53 %), is untouched by this policy; it follows edits to stage paths. Cutting it needs a decision to keep proof overlays out of the stage/index (they still replicate as files), not a watch rule. Not measured further.

## Proof
No worker proof: all four proof slots were held (ages 27-451 s, none stale) at 19:58 and the lane retired instead of waiting. Re-run with `make-proof.py` (T/🧰️scripts/H167) on `watch-policy/🧪️tests/🟦️.ts`; the Python-oracle test will be red in the flattened overlay (sibling file paths), as in H167. Run on this machine, read-only: the Python oracle (35 class rows, 2 backlog cases, 12 churn steps agree), the journal census, the estimate, and a `git check-ignore` pass over the policy names. Never ran: any TypeScript test, typecheck, the Ajv schema check, the scan test, the law tests, `repo land check`.

## Open / not done
- `repo fleet status` and `repo doctor` lines with the top event source: the fleet-status files are in H114/H124 stage bases (schema, texts, operation catalog, help fixture), and the replica `🟦️.ts` is at 3990 of 4000 lines. Needs the fleet-status hook to read the newest journal events (`readEventsV1` after each head) and call `backlogReportV1`; the publisher hook calls `createChurnGateV1().admit` before `appendEventsV1`.
- H167's `viewScratchV1` regex should derive from `classifyPathV1(...)==="ticket-proof-overlay"` after both land (law test then). 
- Vite/Nx drift values (`.vite`, `bazel-out`, `test-results`, `target-*`, `🤖️generated` for Nx) are policy edits plus the Vite fixture lines; deliberately left.
- The hot-set and hint tiers publish by path through `sharedV1`, so the nested-repo skip of the scan is not applied to a path handed in by a hint inside a nested repo.
- Taxonomy admission of the new folder name `👁️watch-policy` under `📁️filesystem` was not checked (the train gate will say).

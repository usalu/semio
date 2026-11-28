not ready: proof pending (the worker run waits for a free proof slot; see "Proof"); stage path: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H186/stage-1 (gate check pending (train); supersedes SP/H182/stage-1; no other stage may touch its files: the replica `🔁️replica/🟦️.ts` is also in H146/stage-1a and H160 per landing-queue, so land after them with `--rebase`)

# Result H186 (11/28): successor of H182

Scripts: T/🧰️scripts/H186/ (`estimate.py` effect on the journal, `stage.py` stage.json writer, `take-slot-and-run.sh` waits for a proof slot, `prove.sh` and `typecheck-window.sh` copies of the H155 runners with the H186 proof folder).

## What the stage holds (19 files, 8 new)
1. `👁️watch-policy` (H182 carried and revised): the extension rule is gone. There is no `ticket-tool-output` class any more and nothing is excluded by extension. Ticket classes are `ticket-generated` (never replicated, the `🗑️generated` rule of CLAUDE.md), `ticket-proof-overlay`, `ticket-script`, `ticket-input`.
   - `toolOutputFindingsV1(activity)` / `toolOutputLinesV1`: names ticket inputs (not scripts, not proofs, not generated) with extension txt/log/jsonl that are at least 256 KiB or were published at least 3 times in 24 h, with size and rewrite count, bilingual line "move it to a folder named 🗑️generated".
   - `createChurnGateV1`: coalescing for ALL paths except the exempt classes (git state, stage register, replica state). More than 4 changes of one path in 60 s: held; shipped when the path was quiet for 10 s, or when the hold ran out (30 s, doubled per consecutive hold up to 600 s); a path still rewritten when its hold ran out is held again at once. Same state asked again (a retry) counts no change; the table is bounded (20 000 paths, held paths never evicted). Injected clock.
   - Tests: fixture vectors (36 class rows, 62 gate steps, 1 tool-output case), the independent Python oracle (standard library, runs here: agree), the consumer law tests of H182 (Nx list, Vite list and fixture, boundary names, live `.gitignore`, `ignore` package as third-party oracle).
2. `🌿️git`: `observeTreeV1` computes the stage tree in a private scratch object directory (alternates to the real objects) and leaves no loose object; `applyIndexV1`/`verifyIndexV1` use it for members (`host.server` false) and the attester uses it for members (`gitStateV1(..., observeTreeV1)`); the archivist keeps `writeTreeV1` because its trees are published. Test in the git test file (tree equal to `git write-tree`, loose objects unchanged, tree not present afterwards, scratch removed).
3. `🔁️replica`: the gate is called in `publishOnceV1` before a changed path is hashed (a hold is returned in `retry`, which the daemon already re-asks after the debounce, hints stay unacknowledged); replica test with an injected clock (4 puts for 7 saves, the newest state after the quiet time, git state never held). The file is 3792 lines (was 3990): the relay moved to the new member `🔁️replica/🛰️relay/🟦️.ts` (relay functions and their two types, 190 lines; the helpers it needs from the replica `pool gone messageOf token segmentName throttled aheadOf` are exported); importers updated: command, replica tests (3 files), attest tests.
4. `🔁️replica/🌊️backlog` (new, with tests): `readBacklogV1` (events behind per attested origin from the attestations and flat heads, journal tail of the worst origin) and `readTicketActivityV1` (per ticket input: publishes and newest size in a look-back, with progress and cancellation). These feed `backlogReportV1`/`backlogLinesV1` and `toolOutputFindingsV1`.
5. Boundary: only the nested-repository skip of H182 remains (the tool-output local-only rule is removed). Vite list derived from the policy (unchanged set).

## Taxonomy
The folder names `👁️watch-policy`, `🌊️backlog`, `🛰️relay` pass the admission rule of `canonicalTaxonomyEmoji` (RGI or Extended_Pictographic plus FE0F; checked with the same two regexes, 👁️ and 🛰️ are RGI, 🌊️ is Extended_Pictographic plus FE0F like the existing `📁️filesystem`). Members below `🤝️shared-worktree` have no taxonomy rows (grep of `🔣️taxonomy.json`). The taxonomy law test itself has not run (see Proof).

## `.git/objects`: why they are in the journal (measured, read-only, 24 h to 20:10)
- They are shipped, not dropped: the root `.git` is replicated by an allow-list (`gitSharedV1`: `HEAD`, `packed-refs`, `refs`, `objects` without `tmp_*`), contrary to the sentence in CLAUDE.md. Peers need the objects: the archivist's stage register names blob and tree ids, and a member applies the stage with `update-index --index-info`, which fails with `objects-missing` without them; the git view of a member reads the archivist's commits. So `.git` cannot be dropped from watching and the journal.
- What is wasted: 31 785 object events on 9 658 paths. 5 994 paths were written once, 3 664 paths were written 2 to 13 times by different machines with the same sha-256: 22 127 events (70 %) are echoes. All sampled multi-writer objects (150 of 3 222 paths with 5 or more writers) are TREES (`git cat-file -t`); singletons are blobs (79) and trees (71). Cause (read from the code, matches the data): every machine runs `git write-tree` on a private copy of its index to attest `indexTree` and to compare after each stage apply; that creates the same tree objects as loose files on each machine, and each machine then publishes them again. First writers: `g1-server` 6 071 paths, `g1-m11` 2 186, others fewer; the same object appeared 13 times, 4 s to 355 s apart.
- Fix in the stage: members observe the tree in a scratch object directory (item 2). Expected: the echo events go away (22 127 events, 8.5 MB of 1.9 GB; the saving is events and apply work on 14 machines, not bytes). The archivist still writes real trees. Risk: a member no longer holds a tree object it computed itself; `diffTreeV1(known.tree,…)` on a member then needs the archivist's tree to have arrived, otherwise the stage waits with `objects-missing` and retries (existing path). Not proven on a worker yet.

## Effect on the last 24 h (`estimate.py 24`, 62 334 events, 1 896 MB; gate values as in the stage except maximum hold 600 s)
- churn gate alone: 61 667 events, 1 380 MB (bytes -27 %): `l3dfill-run1.txt` 339 events / 837 MB to 47 events / 390 MB, `l3dconv-run1.txt` 122 / 484 MB to 68 / 345 MB. The remaining bytes come from bursts with 45 to 150 s pauses (each burst renews the free allowance) of an 11 MB file.
- git objects, lower bound (later writes of a path another origin wrote) 22 127 events / 8.5 MB, upper bound (every member write) 22 584 / 9.0 MB.
- both rules: about 39 000 to 39 500 events (63 % of before), about 1 289 MB (68 %).
- Not yet done (decision): a size-aware allowance (one free change per window for files of 1 MiB or more) would cut the remaining log bytes; it is a policy value plus a third argument of `admit`.

## Proof (what ran on a worker, what only I read, what never ran)
- Ran on this machine, read-only: the Python oracle of the policy (36 class rows, 2 backlog cases, 62 gate steps, 1 tool-output case: agree), the journal measurements and `estimate.py`.
- Worker proof: see the section "Worker run" below, filled in when the run finishes. Until then nothing of the TypeScript ran.
- Never ran: the real land typecheck of this stage (T/🧰️scripts/H186/typecheck-window.sh), `repo land check`, the taxonomy law test, the Ajv schema check outside the test file.

## Not done
- `repo fleet status` and `repo doctor` lines: not wired. The reading side exists (`🌊️backlog`, policy line functions, bilingual texts); the fleet-status schema (5 319 lines) and the doctor protocol (areas, facts, rules, texts, oracle, fixtures) need a new source/area in about twelve places each; I stopped at the context limit. Plan: fleet-status source id `backlog` (fact `{over, top, findings}`, renderer prints `backlogLinesV1`/`toolOutputLinesV1`), reader `readFleetBacklogV1` in `📥️readers` using `readBacklogV1` on `fleetStoreRootV1`; doctor area `replica` with rules `replica-backlog` (warn) and `replica-tool-output` (info, fix kind `ask`: move to `🗑️generated`).
- H167's `viewScratchV1` regex should derive from `classifyPathV1(...)==="ticket-proof-overlay"` after both land.
- Size-aware gate allowance (above).

## Worker run
(pending)

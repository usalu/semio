# 🧩️ Our stages against each other and against the queue (read only, 27 December, 05:39 CET)

## Ours (updated 27 December, 05:48 CET)

| Stage | Files | After | Shares files with |
| --- | --- | --- | --- |
| unit-timeline | 10 | 5a8, b7-source | cargo-need: 6 files |
| cargo-need | 17 | b7-source | unit-timeline: worker, server, scheduler, offload client, types, execution schema. Three of them conflict |
| miss-class | 6 | cache-auth | none of ours |
| cargo-handover | 17 | b7-source | none of ours |
| cargo-handover-where | 4 | cargo-handover, stage-pool (fast-landings) | none of ours |
| retry-signed | 7 | nothing | none of ours |
| cas-policy-native | 4 | nothing; the main session lands it in one batch of small stages after b7 | none of ours |
| gate-submitted | 9 | b7-source; lands together with one line of fast-landings in `🚉️land/🛰️remote` | none of ours |

All of them are written and their source changes read once by the coordinator (tests and vectors were not reviewed line by line); none is tested (27 December, 05:58 CET).

cargo-need grew: the stop of a run for lack of memory needed a typed cause all the way to the requester. So the first statement here ("none share files") is no longer true.
Order: 5a8, b7-source, cache-auth, unit-timeline, then cargo-need based on it, miss-class anywhere after cache-auth, then the handover.
cargo-need is put on top of unit-timeline after the test result of unit-timeline.

## common-batch-7 was outdated in 18 files (solved: b7-2-source-stage replaces it)

Compared by hash: the recorded base is neither the live version nor the one of 5a8.

- 3 have conflicts: `🛰️remote-operation/🔌️client/🟦️.ts`, `⚙️operations/🗜️runtime/🔣️.json`, `⚙️operations/📖️help/🗜️runtime/🔣️.json`. The last two are probably generated from the catalogue (by name, not checked), then generate them again instead of merging.
- 14 merge without conflict, among them `⚙️operations/🔣️catalog.json` and `Cargo.lock`. A clean merge is no proof that the result is right.
- 1 is new in b7 but already exists on live: `🛰️fleet-fetch/🐍️uv/🧪️tests/🎟️claim-lifecycle.json`.

Seen in the client and its schema: b7 lacks `--worker-verify-lock`, which is live. Taken as it is, b7 would remove it.
Merged versions of these two files (5a8 plus b7, both sides kept): `~/.local/share/semio/b7-remote-operation-merge/{client.ts,schema.json}`. They parse; they are not type-checked or tested.

## One combined check stage (27 December)

Built on `check-b7-stage` (5a8 and b7 together) with `land-chain-stage.py`. Contents in this order: cache-auth, unit-timeline, cargo-need, miss-class, retry-signed, cas-policy-native, cargo-handover.
Not in it: cargo-handover-where (needs stage-pool of fast-landings). gate-submitted and land-circuit-stage must land together.

One queue place, one command: first the typecheck of the whole stage, then all test files in one `repo stage test`.
Built 27 December, 06:02 CET: `~/.local/share/semio/rce-check-stage` (460 files, 28 deletes, no conflict; with gate-submitted and land-circuit of fast-landings). Test files: `combined-tests.txt` (48), run by `combined-check.sh`.
Red files are run once more on `check-b7-stage` alone, to tell our reds from existing ones.

# WASIp2 Re-Proof on the 2026-12-10 Tree

## Result

| Step | Result |
| --- | --- |
| Fresh snapshot (`.cache/s/p2`, 4160 watched inputs, 11403 closure sources) | Done. All closure sources still hash to their snapshot blobs (0 mismatches). |
| WASIp2 component build | **Compiles and links** (158 min cold, 5000 MB grant). SHA-256 `68b02e058edfae2fd77706522c212cc4e72e93b41a2508004f0fe788ad79abc2`. Post-build audit passed. |
| Descriptor Pack and JSON | Drift found, **intended** (three icon ids), committed descriptor regenerated from this guest. |
| Actor invocations | **8/20 pass, 12/20 fail.** Blocker below. |

## Blocker: editor edits are refused by the original publication receipt law

All 12 failures are the editor roles (2D constrained inline, constrained file-picker, lifecycle en/de, renderer inline, renderer file-picker; 3D lifecycle en/de and translation; 5D lifecycle en/de and checkpoint). Every viewer passes (2D, 3D, 5D, en and de), and the two cancel scenarios pass (constrained import-cancel, renderer file-picker-cancel).

Every failing log has the same shape: genesis, history and acknowledgement succeed, the first edit fails with

`original-turn.native-return-refused: authority (invariant-violated): InvariantViolated: original publication full receipt is smaller than its already received effects`

The refusal is raised in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs` (`collect_original_publication_receipts`, the `subtract` closure). The file itself has not changed since Dec 5. The window `posted` it subtracts is larger than the producer's full receipt for the bound family.

This is not a Dec 8 regression of Puzzle component code. Dec 8 passed 20/20 with the same guest. Everything that moved since then is shared framework code that other sessions are editing (about 281 uncommitted files under `🧰️framework`, among them `🧵️job/⏱️context`, `🧵️job/🕰️clock-identity-and-budget`, `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication`, `🔌️plugin/🛠️tool-machine`, `🌱️value/🧬️retained-clone`) and the Puzzle retained-kit work of the performance ticket.

Strongest lead: the performance ticket's status of Dec 9 lists the 2D `original_node_emission_publishes_and_undoes_with_exact_receipts` law as red, because the 2D publication preparation is unfunded (`RetainedCloneProgress::default()`). A full receipt of zero against effects already received by the window yields exactly this refusal. The 3D and 5D editors fail the same way, so the same unfunded preparation pattern probably sits in their retained publication too, or the shared window posting accounting changed under them. No Puzzle source was changed by this lane: I could not isolate a single Puzzle-owned defect, and the shared code is being edited live.

How to reproduce without a rebuild (about 20 s): `claude-rerun-scenario.sh <output> <log> 's.puzzle.puzzle2d@1/*#editor' --genesis --add-node` against the kept verification output below. A diagnostic print of (family, full receipt, posted, before) at the refusal needs one incremental rebuild of the snapshot lane (the lane is warm now).

## Fixes made

- `puzzle_source_snapshot.py`: the snapshot now includes the root `📋️build-owners.json`. The `MutationLeaf` derive finds its workspace root by that file paired with `📋️project.json`. Without it the root resolved to the live checkout above the snapshot and 78 errors came from `semio-os-store-space-schema` ("descriptor owner does not exactly match source owner").
- `🌎️hub/Cargo.lock`: refreshed offline (`cargo update --workspace --offline`). Other sessions added `semio-framework-replication`, `semio-framework-value-native-owned` and `semio-framework-pack-json` dependencies without relocking, so every `--locked` build failed.
- `🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/🛂️.descriptor.semio` and `🔣️.json`: regenerated from the verified guest. The only change is three icon ids: 2D editor target volume `circle` to `target`, 3D and 5D editors target volume `circle` to `box-select` (the Puzzle manifests in source already say so). Pack 288805 to 288809 bytes.
- New scripts: `wsp-check-wasip2.py` (the Dec 8 check script, but calling the pinned Cargo directly, as a snapshot lane must) and `wsp-verify-wasip2.py` (the verify script with the stale live-style source audit replaced by `audit-snapshot-closure.py`, because the stamp holds only watched trees and refused the 9292 closure paths outside them).

## Other observations

- `claude-build-retry.sh` treats a scheduler wait past 300 s as retryable, which is correct here; three attempts were needed because of the lock and snapshot-root errors above.
- Host: 16 GB with 3 to 4 other cargo lanes, admission waited about 10 to 25 minutes per attempt. `/home` inodes now 509k free (92% used). The snapshot `.cache/s/p2` (about 150k inodes) is kept so the next rebuild is incremental; delete it when the ticket closes.

## Files

- Created: `wsp-wasip2-dec10.md`, `wsp-check-wasip2.py`, `wsp-verify-wasip2.py`, `🗑️generated/wsp-logs/` (build.log, verify.log, stamp.tsv, retry outputs).
- Changed: `puzzle_source_snapshot.py`, `🌎️hub/Cargo.lock`, `🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/🔣️.json`, `🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/🛂️.descriptor.semio`.
- Kept for follow-up: verification output `🗑️generated/guest-current-e2laq_p5` (245 MB, holds the transpiled component and all 20 logs); linked component under `🗑️generated/builder/lane-wasip2`.

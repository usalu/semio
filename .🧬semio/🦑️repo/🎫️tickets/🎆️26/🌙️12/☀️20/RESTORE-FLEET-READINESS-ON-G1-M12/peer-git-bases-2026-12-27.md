# Git bases for the preserved peer sample

The [42-path comparison](peer-42-comparison.md) combines two protected local captures with isolated g1-server file observations. Run `20261227T033459238Z-65727-69glia` used [peer-git-bases.py](peer-git-bases.py) to compare those exact hashes with blobs read from local HEAD, the index and the remote-tracking ref. Git optional locks were disabled. The reference IDs and index SHA-256 were equal before and after the batch. The reader did not fetch, write Git objects, change refs, alter the checkout or query the current store head.

- Of the 25 peer file hashes, nine match a tracking-ref blob and one matches the byte-identical HEAD, index and tracking-ref blobs. The other 15 match none of the blobs read under the budget. The peer hash is unavailable for 17 of the 42 paths. Nine rows have one or more references skipped by the 32 MiB aggregate read budget.
- One older local capture matches an inspected Git blob. None of the 42 later local captures matches an inspected Git blob. This establishes divergence from those observed reference bytes. It does not establish when the edits were authored, whether they have been published by any other worker or whether older local versions contribute edits that must be retained.
- The nine tracking-only matches include seven Cargo lockfiles, the actor-reservation state module and the browser action-handoff schema. Their common tracking reference makes it possible to review the local delta against those exact bytes. Authorship and whether a further fleet revision changed the file still require separate evidence.

## Download claims

The independently rehashed [g1-server sample](peer-sample.md) of `download-claims.ts` exactly matches Git blob `b060e5a24ed2b6f5dfdd1283a8b0e1ff300cecd2` at HEAD, the index and the tracking ref. All four observations are 5,370 bytes with SHA-256 `0706f4563a48302b935b631aa2d85f479fc33466abc688c2b5475e1e1f826204`.

The 5,885-byte local file remained stable during the later read in run `20261227T033356046Z-58632-i2br2m` and matched the [independently verified custody copy](live-download-claims-custody.md), SHA-256 `e57d22e01fb0b4555bb3c270d84704f6113db71f2d169de43c57a69461c1aa4a`. Its two other captured versions also differ from the peer base. This path is a concrete candidate for reconciliation once authorship and the current folded-store base are positively established.

A second in-memory comparison rechecked both byte hashes before locating seven replacement hunks and one insertion hunk. The changed regions include the claim representation, descriptor comparison, reservation lookup and claim handling. These are code differences to carry into reconciliation review. The analysis did not copy file contents into the ticket or apply any hunk. Run `20261227T033740177Z-85545-qrvhf3`.

## Current advertised Git ancestry

`git ls-remote` returned actual remote WIP tip `50d29c53c111ca25e3ad8cdd60aba3915e9b435d`. The local tracking ref remained `0787ec953e7b2e3d99b740f61f9e43a8c574fe84`, eight commits ahead of local HEAD. The actual remote commit object was absent locally.

Two read-only hosted comparisons both returned the requested base as the merge base. The advertised tip is nine commits ahead of local HEAD with no commits exclusively at local HEAD, and one commit ahead of the local tracking ref. This verifies simple ancestry of the committed tips, independently of the uncommitted local tree and the live replica journal. No fetch, ref update or working-tree operation was performed.

| Observation | Run |
| --- | --- |
| Advertised remote ref | `20261227T033905369Z-94995-46wil6` |
| Remote compared with local HEAD | `20261227T033924083Z-96983-bgwh2f` |
| Remote compared with local tracking ref | `20261227T033924083Z-96982-o5llc5` |
| Remote Git blob bytes independently hashed | `20261227T033937573Z-98447-wfmrr0` |
| Nine single-parent links verified end to end | `20261227T034014608Z-3217-d0vr6y` |

The remote `download-claims.ts` at that exact advertised tip is also 5,370 bytes with the same Git object ID and SHA-256 as the observed peer file and all three local Git references. This rules out a difference introduced by the newer archived commits for that specific path. The current folded live store remains a separate release check.

## Protected candidate delta

[The verification script](verify-download-claims-delta.py) generated a Git unified delta from the independently matched base to the 5,885-byte local candidate. Git parsed its statistics as 10 additions and seven deletions. A separate byte-level hunk reader checked the base context and reconstructed the exact candidate SHA-256 without applying the patch to any tree. A second read confirmed 5,826 bytes and mode `0600` for the protected artifact at `~/.local/share/semio/replica-recovery/g1-m12-20261227-download-claims-delta/download-claims.patch`. Its SHA-256 is `65964c6ec5a62fbcef4d6f84888e143addb5dec023059de7cd3481a20d148798`.

The candidate is held outside the worktree and must be reconciled against the validated live store winner before release. It is an additional same-volume recovery artifact. Runs `20261227T034206328Z-17356-j6y2s0` and `20261227T034219216Z-18828-tratr0`.

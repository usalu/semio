# Remodel Pages deployment review

Reviewed the ticket installer, audit, release verification script, and shared static-site transaction. This was a read-only code review; no publication or transaction was run.

## Findings

1. **High — tracked files in broad namespaces are treated as publisher-owned.** `📜️install-remodel-pages.ts:31–33,67–86` marks all tracked files under `assets/`, `🔌️plugin-modules/`, and `🖼️assets/` as generated. If absent from the candidate they enter `obsolete` and are removed; if present they may be overwritten. Clean Git status only means these files match the checkout, not that they belong to this publisher. The three explicitly hashed design sources receive an identity check, but other unrelated tracked files have no ownership check. Use a prior verified ownership inventory or another explicit ownership boundary before removing or replacing files.

2. **High — recovery can overwrite edits made after an interrupted transaction.** The installer invokes `recoverStaticSite` before checking host or checkout status (`📜️install-remodel-pages.ts:109–115`). Recovery moves installed entries away and restores saved entries without verifying current contents (`📤️installation/🟦️.ts:132–157`). If a user or another worker edited an affected file after interruption, running the installer can discard that edit even when Git would subsequently report a dirty checkout. Recovery needs identity/conflict checks before mutating and a safe conflict path.

3. **Medium — verification evidence does not establish an immutable browser-tested candidate.** The audit runs before browser tests and its hash is recorded after them (`🐍️release-verify-1226.sh:11–14,39–65`). The server reads the mutable candidate throughout. The installer checks that candidate files match the earlier audit, but no snapshot or end-of-test re-audit proves the browsers saw those same bytes. Concurrent modification and restoration can produce a passing marker for bytes that were not the tested release. Verify an immutable snapshot, or establish equivalent identity and exclusive access throughout testing.

4. **Medium — the release script can report success without producing authorization.** With successful browser checks but no `SEMIO_REMODEL_EXPECTED_CORE_SHA256`, the marker-writing block is skipped and the script exits zero (`🐍️release-verify-1226.sh:53–67`). The installer correctly refuses the missing marker, but an orchestrator relying on the script exit status can misinterpret verification as release-ready. Require the expected digest or clearly separate the non-authorizing mode.

## Transaction observations

The shared installer validates relative paths and rejects symlink ancestors, stages files separately, journals before changing the checkout, and attempts rollback on errors. These protections do not solve the ownership and recovery conflict cases above. The installer rehashes candidate contents before and during staging and checks the audit-marker hash before a non-dry-run install.

## Recheck of updated helpers

The installer now compares replacement and removal candidates with blobs from a pinned Git tree and no longer automatically recovers an existing pending transaction. The verifier requires an expected core digest, uses a cooperative build lock, and compares a full post-test audit. These changes address the reported dirty-recovery scenario, later changes to previously deployed files, and ordinary cooperating-build changes during verification.

Remaining issues:

- `🐍️release-verify-1226.sh:10–15` checks the expected digest before removing an old `release-passed.json`. If a prior run succeeded and the next invocation omits the digest, that invocation fails while leaving the old marker and audit intact; the installer can still accept them. Invalidate the previous marker before any failure path that represents a new verification attempt.
- The verifier invokes `/usr/bin/lockf` directly (`:12`), which is not portable to native Linux or Windows and bypasses the repository tool interface. Use the cross-platform repository lock interface.
- The pinned tree establishes byte identity, not ownership: all files in that prior tree under the broad generated prefixes remain eligible for removal or replacement. An unrelated tracked file already present in the pinned tree is still affected. An explicit prior publication inventory or another verified ownership boundary is needed if those namespaces contain other material.
- The build lock only coordinates processes that honor it. A writer that ignores the lock could modify and restore a candidate between the two scans, so the scans do not prove an immutable browser-tested snapshot. The exposure depends on the shared-worktree workflow.

No site publication or product/staging edits were performed.

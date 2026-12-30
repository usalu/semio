# The two patches without a turn (22 Dec, 16:00, read-only; nothing applied)

## older-version-wins: the half-applied state is a fault

In the tree: unsealed no longer means receive-only, automatic orders keep unpublished files, the tiers rules, schema, vectors and tests. The nine "changed since" and two of the "before" hunks are later imports and comments around lines that are all there.

**Missing: "a blob in the store proves nothing"** (Rust `holds_published_bytes` and its two callers in `engine-follow/sets`; TypeScript `replacesLocal` in `materialise`, `|| existsSync(blob)`). A publish stores the blob before it decides about the event, so a held-back edit counts as published.

| Path | State |
| --- | --- |
| Rust, one incoming put | solved differently: the later kept-content gate refuses bytes the lineage does not know |
| Rust, a member of a change set (`state_of`, `delete_state`) | **open**: the member is `Ready`, the set swaps or deletes it; I saw no copy to `lost/` before `commit_set` |
| TypeScript, incoming put with no applied row | **open**: replaced, copy in `lost/` |

Verdict: still needed. Found by reading, not reproduced. The shared fixture's case "stored bytes that no event carries are not published" covers only the path that is already safe. Why the hunks are gone is not established: `g1-server` wrote `engine-follow` at 05:45 over the committed version, and that content has the old form.

## incoming-merge: nothing to apply

It is a preview of what the replica merges itself once sync is on. Applied by hand today it breaks imports. Per file (live loses / gains):

| File | Loses | Gains | Verdict |
| --- | --- | --- | --- |
| `Cargo.lock` | 5 dependency lines | pixels image, jpeg, png, raster lines | wrong to apply: cargo writes it from the manifests; changed here since (14:25) |
| `unit-cache/compiler-delivery` | the frame protocol (plan and lease types, once-only delivery); `delivery.test.ts` then fails | owner-supplied delivery that must be complete | a design choice of another machine, not a fix; nobody supplies an owner here; decide with the author |
| `sealed/trampoline/group` | nothing | read sessions released by `releaseNxAuthorizerReadSessionV1` | not now: that function is not in this tree |
| `mcp/release/tests` | the assertion on the old artifact-plan text | asserts `--bins` | both texts are in today's source; harmless, not needed |
| `native-build/component-pass` | the inline merge of the retained attempt | retained units kept per pass, finished outputs not charged twice | still wanted, patch no longer applies, `retainRunUnitsV1` and `retainedMatchV1` are not in this tree; changed here since (14:48) |
| `process/leases` | nothing | `open` waits for the admission gate by default | still wanted, applies cleanly, self-contained |
| `sidecar/ready` schema | nothing but one list line | held stages (`grant`), texts EN and DE | stale: `g1-server` wrote a newer version at 13:19 |
| `sidecar/ready` | nothing but changed signatures | held stages, reinstall brake | stale the same way; needs `build/holds`, which is only in the journal |
| `sidecar` | nothing | reinstall brake on sidecar children | needs `build/holds`; changed here since (14:33) |

Remote versions checked against the journal at 16:00.

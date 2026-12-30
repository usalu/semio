# 🔀 Bringing the rolled-back work back into the shared tree

LIVE = `/Users/ueli/Documents/semio`. BASE26 = `/Users/ueli/Documents/.semio-recovery-20261227-024651/worktree` (this machine at 02:46 on 27 December, before the rollback; read only). S26 = `/Users/ueli/t/s26` (BASE26 plus today's fixes). STAGE = `/Users/ueli/t/merge`.

`STAGE/plan.json` lists every rolled-back path with a verdict. Per path: ours = LIVE (rolled back, then edited by others since), base = the common ancestor (`base`: a store hash, readable at `/Volumes/semio-store/v1/blobs/<first two>/<hash>`, or a git commit), theirs = the kept version, equal to BASE26 except later evening edits. The merged result, with diff3 markers for conflicts, lies at `STAGE/<path>`.

Rules
- Work only in STAGE. Never write to LIVE, BASE26 or S26. No git command that changes anything.
- Only paths of your area with an entry whose `mtime` is before 27 December 02:50 (epoch 1798336200); drop the others from your part.
- Use the S26 version as "theirs" when it is newer than the kept one: redo the merge for that path (`git merge-file -p --diff3`).
- New files of S26/BASE26 that LIVE lacks and that the merged files need belong to the stage; check why LIVE lacks them (deleted on purpose by others, or never published).
- Resolve every conflict by reading both sides: keep both intentions. LIVE's later adaptation to newer framework signatures wins on form, our side wins on behaviour. Never drop someone's line without a reason written down.
- After resolving: no conflict marker left, `rustfmt --check` parses (a parse error is a failure, formatting is not), JSON parses, TypeScript: `bun build --no-bundle` or the tests of the file.
- Write `TICKET/merge-<area>-dec27.md`: counts, judgement calls, open points. Nothing lands; the coordinator lands it.

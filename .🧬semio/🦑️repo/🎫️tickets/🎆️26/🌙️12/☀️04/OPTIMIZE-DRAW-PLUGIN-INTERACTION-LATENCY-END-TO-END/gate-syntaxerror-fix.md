# Gate SyntaxError: missing export snapshotRequirePackedManifestV1

## Cause
The failing process is the parent door (live tree, not a lane copy; the lane copies under `~/.l/3f08/s/repo-*` are old and consistent, neither file has the export). The door statically imports `snapshot/🟦️.ts` at start. With the late snapshot the door then waits in the capacity queue for minutes (logs: 473 s) and only afterwards dynamically imports `🧊️frozen/🟦️.ts` (snapshot/🟦️.ts line ~723). Meanwhile another machine's packed-manifest edit landed (05:07:06, both `🟦️.ts` and `🧊️frozen/🟦️.ts`). The new `frozen` imports `snapshotRequirePackedManifestV1`, but Bun links it against the old, already-loaded `snapshot/🟦️.ts` instance, which lacks it. No import cycle is involved; fresh processes load both files consistently, which is why single imports succeed.

## Fix
`snapshot/🚪️door/🟦️.ts`: new `snapshotWarmCaptureV1` loads frozen, frozen selection, manifest, manifest worker and copy modules, and the door calls it before queueing for capacity (when `snapshotAdmitsFirstV1`). The capture graph then comes from one generation of the tree regardless of the wait.

## Verification
- Two repros after the other machine's edit completed no longer showed the error (capture passed).
- `bun test ./🧪️tests/🟦️.ts` in `📸️snapshot`: 41 pass, 0 fail.
- Repro logs: `🗑️generated/gate-repro*.log`.

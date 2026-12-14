# PDF Issued Cut Byte Verification

13 December 2026 at 23:09 UTC

The official grouped editor receipt checks selected compiler inputs and the emitted editor component. It does not cover every changed workspace lock or every other file in the canonical stage. The new ticket verifier uses the repository's own land reader and checkout snapshot holder to check these additional inputs.

1. Once the full canonical locks are staged, freeze the stage's exact postimages and explicit deletions. The verifier derives them from the same changeset representation used by `repo land` and creates a new manifest file.
2. Run guarded `repo land` with its standard checks and require the landed outcome. Verify the live bytes against the frozen manifest. Request a fresh source cut from the official PDF launcher and record the full digest issued by that command.
3. While the issued generation is held, verify that its canonical checkout rows contain each expected hash and that its physical files match those hashes. For deleted paths, verify absence both in the rows and on disk. This proof accompanies the grouped publication and bilingual browser receipts.

From the workspace root, set `T` to this ticket folder, `STAGE` to the landed canonical stage, `MANIFEST` to a new path in `$T/🗑️generated`, and `CUT` to the full launcher-issued digest:

```sh
repo tools exec --light bun -- "$T/verify-landed-pdf-source-cut.ts" freeze "$STAGE" "$MANIFEST"
repo tools exec --light bun -- "$T/verify-landed-pdf-source-cut.ts" verify-live "$MANIFEST"
repo tools exec --light bun -- "$T/verify-landed-pdf-source-cut.ts" verify-cut "$MANIFEST" "$CUT"
```

Managed run `20261213T230901414Z-62511-nmqrjv` froze the actual private canonical candidate as 55 changes before full lock settlement. Its byte fixtures accepted matching held rows and rejected a wrong row, a deleted path that reappeared, and a changed lock. Managed run `20261213T230932135Z-64077-t26ccc` held a real repository snapshot through the standard checkout owner, verified the exact Hub lock and root entry script along with an absent path, and then rejected a deliberately different lock hash against the same snapshot. The final official cut has yet to be issued.

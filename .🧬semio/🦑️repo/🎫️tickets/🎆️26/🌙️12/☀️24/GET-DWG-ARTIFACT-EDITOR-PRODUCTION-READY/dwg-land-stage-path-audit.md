# Land stage path contract

`🏗️build/🚉️land/🟦️.ts:152–162` implements `repo land checkout`: it retains each live base by hash under `base/<sha>` but stages editable contents at `tree/<checkout-relative-path>`. `stage.json` contains stage metadata, base hashes and deletes, not a path-to-flat-blob payload map. `landChangesetV1` at lines 187–207 walks the tree and reads regular files at these paths; its walker does not treat symbolic links as regular files. `repo stage` executes against this same stage overlay. `landPathV1` lines 81–86 independently applies the policy length limit to the checkout-relative path.

No supported flat/blob/bundle stage or approved scratch owner was established in these inspected contracts. A short stage root is not a solution when the user requires temporary inputs under the ticket and that ticket tree reaches 286 characters. The existing ticket candidate and tested patch remain reviewable; no Cargo, stage, land, remote job or source mutation was started by this audit.

## Patch-stage correction

`🎭️stage-run/🩹️patch/🟦️.ts::readPatchStageV1` does support a compact, bounded `patch-stage.json` and patch, verifies existing source preimages and postimages, and produces an in-memory changeset. `🎭️stage-run/🦀️cargo/🟦️.ts:148–160` explicitly recognizes that format for `repo stage cargo`. The normal land CLI calls `landChangesetV1`, requiring `stage.json` and tree, and `🧭️flow/🟦️.ts:30,97–98` refuses an externally supplied in-memory changeset for any mode except check. The inspected path therefore establishes scoped Cargo validation, not patch-stage atomic land. Its preimage reader requires existing files; it does not cover new-file creation.

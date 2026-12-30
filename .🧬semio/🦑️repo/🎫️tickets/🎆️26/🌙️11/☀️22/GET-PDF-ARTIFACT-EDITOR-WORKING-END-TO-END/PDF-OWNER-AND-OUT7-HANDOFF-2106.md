# PDF owner and out7 handoff

Read-only observation on 2026-12-26. No product file, candidate site, selector or Pages checkout was modified.

## Ownership

The existing `pdf-owner-graph-check.mjs --check` passed against `pdf-owner-graph-baseline.json`: generated runtime closure is `stdio → stdio-pdf`; target app is `s.stdio.pdf@1.7/*#editor`; prototype package is `semio-hub-stdio-pdf-1-7-editor-prototype-component`. Variant, playground and descriptor owner metadata agree. PDF native factory receipts and both native catalogs still identify the existing stdio provider. The physical PDF artifact definition, prototype manifest and component descriptor still exist at their baseline stdio paths. No visible completed owner migration justifies changing the selector. These checks are a metadata/physical-path observation, not proof that no in-progress split exists elsewhere or that current candidate sources are frozen.

The prior successful `🗑️generated/rel5.json` capture has status 0 and a provenance receipt, and its captured graph root points to the same prototype package and manifest under `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️pdf17-editor-prototype`. The paired `rel5-coreproof.json` records the resulting plugin delivery inventory. This historical seal does not certify Rel10. The later `rel9.json` has status 2 and no receipt; it is not a successful release witness. Rel10 capture and `out7` were absent at observation time, so no current artifact or browser acceptance is asserted.

Recheck just before choosing a future release if the reported split lands:

`repo tools exec --light bun -- '<ticket>/pdf-owner-graph-check.mjs' --check`

If it fails, stop and inspect the new authored authority, component manifest, catalog, dependency closure and exact capture; do not mechanically replace the baseline or switch the package based on a directory name. Existing harness `build-current-slim.cjs`, `assemble-current-release.cjs` and `build-pdf-site.ts` are pinned to this current single-editor package and must be revised coherently if the authority moves.

## Pages handoff checklist

1. Wait for successful Rel10 capture and receipt, exact stage, static audit and matching `rel10-coreproof.json`. Complete the requested acceptance against the exact `out7` bytes, including required browsers/locales, large-file reopen, editing and accessibility; investigate failures instead of treating old evidence as current. Rerun the owner check if source ownership changes.
2. The target `../pdf.semio-tech.com` currently has `.git`, `CNAME`, and `README.md`; its CNAME is `pdf.semio-tech.com`. Preserve unowned files and repository metadata. This observation is not a guarantee against concurrent checkout edits.
3. Run the existing installer against the exact validated distribution first with `--dry-run`, review its counts and refusals, and do not override conflicting files or malformed paths:

   `repo tools exec --light uv -- run --no-project --offline python '<ticket>/make-site.py' '<ticket>/🗑️generated/out7' ../pdf.semio-tech.com --dry-run`

4. Only after those checks pass and installation is authorized, repeat that command without `--dry-run`. The installer verifies links, portable paths and sizes; preserves unowned files; stages and verifies bytes; publishes entry pages after assets; and records owned digests in `.semio-pdf-pages.json`. It requires ticket output and checkout on the same filesystem and fails on unexpected modifications. Re-run the dry run for zero pending changes and independently confirm installed core digests against the sealed proof. Preserve exact acceptance/provenance evidence under the ticket.
5. The existing handoff states that the user handles commit and push. No Git mutation or external publication was attempted here. Live Pages behavior cannot be claimed until the user publishes and it is independently checked.

The release runner now additionally requires `rel10-site-seal.json` before browser groups can start. The reconciliation rehashes the full inventory; run the installer with `--site-seal <ticket>/🗑️generated/rel10-site-seal.json` for the preview and the actual handoff. The installer independently checks the exact source inventory and matches staged copy bytes before touching the destination. A changed static distribution or a mismatch in the packaged JavaScript factory, bridge or descriptors refuses handoff. See RELEASE-SITE-SEAL.md.

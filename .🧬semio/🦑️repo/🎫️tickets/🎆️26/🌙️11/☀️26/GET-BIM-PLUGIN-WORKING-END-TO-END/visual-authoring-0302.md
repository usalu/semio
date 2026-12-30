# Visual review authoring

`bim-pages-visual-authoring.mjs` exposes `preparePagesVisualChecklistV1({ evidenceDir, candidateSha256, browserProofBytes, signal })`. It validates the pinned proof, pending manifest, and screenshot bytes and returns the identities, inspection descriptions, hashes and paths with status `pending`. The verifier exposes a shared pending-evidence validation function; checklist preparation creates no approval records.

After actually inspecting every listed screenshot, call `assemblePagesVisualVerdictV1({ evidenceDir, candidateSha256, browserProofBytes, reviewer, approvals, signal })` with an explicit array of every `{group, check, screenshot, sha256, result: "pass"}`. The helper validates the evidence again and rejects missing, duplicate, extra, changed or non-passing approvals. The returned local record must be saved by the caller, which must continue to revalidate it at publication. Reviewer identity is locally asserted.

The combined authoring and verifier tests passed (three tests, run `20261230T030220990Z-49938-5j5rj8`), covering pending checklist, complete explicit approvals, missing, pending and changed approvals, tampered screenshots, and the verifier's independent SQLite vectors. No production checklist, review, browser or Pages operation occurred.

Files created: `bim-pages-visual-authoring.mjs`, `bim-pages-visual-authoring.test.mjs`, and this report.

The pending validation extraction and both existing public APIs passed the combined three-test run `20261230T030836504Z-27987-8mqovu`. Files updated: `bim-pages-visual-verdict.mjs`, `bim-pages-visual-authoring.mjs`, and this report.

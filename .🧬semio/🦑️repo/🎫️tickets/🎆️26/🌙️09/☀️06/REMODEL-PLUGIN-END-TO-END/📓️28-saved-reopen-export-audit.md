# Saved reconstruction export audit

The historical 51704 Chromium run reopened the 5,366,210-byte Synthetic Orbit backup and exported seven independently parsed formats in 42.639 seconds (`🗑️generated/28/resume-formats-0301/report.json`; see `📓️28-release-resume.md`). That is evidence for that historical candidate and backup, not for the current authored release or the 36-photo result. Earlier WebKit finished-model reload and list reopen passed; its subsequent photo and GLB sessions closed or crashed without a diagnosed cause (`📓️28-webkit-storage-audit.md`).

The current authored reconstruction group (`📜️verify-remodel-local-site.mjs`) runs its GLB exports before `shell-reopen-reconstruction`. The latter checks saved archive capture, reload, restored summary and opening progress (`🧪️remodel-live-journey/📜️shell-steps.mjs`), but does not export the reopened reconstruction. Its separate `document` step imports the downloaded backup in a fresh page and compares result counts, then closes that page without exporting (`🧪️remodel-live-journey/📜️journey.mjs`). Thus a current successful gate would not itself prove the reconstructed mesh remains exportable after either saved reopening path. No current authored release browser run has passed yet.

The concrete next verification is to run the existing real GLB export/independent geometry parser against the reloaded finalized reconstruction, and separately against the freshly imported backup before closing its page, with receipt-bound evidence. This is a coverage gap, not evidence that the product export is broken; the historical c5 page cannot validate the current saved-status selector. No production or verifier code was changed in this audit.

## Authored gate change

The authored reconstruction journey now exports the finalized baseline and repeats export after the fresh backup import, browser reload, and opening that same document identity from the library after creating a different active document. Each route is compared with the baseline. A glTF Transform parser reads indexed triangle positions, indices, and world transforms into a SHA-256 witness; Sharp decodes a referenced base-color texture. The evidence validator requires all three matching geometry witnesses, positive texture checks and both reload/list progress covers. Historical non-authored diagnostics retain their previous route and parsing requirements.

A neutral triangle fixture and independently constructed glTF/PNG test exercise matching, modified coordinates, changed node transform, and missing texture. Evidence tests reject absent or mismatched witnesses for every route. These and existing verdict tests passed 15/15; authored coverage tests passed 2/2; changed modules passed `node --check`. No candidate browser run was performed and no actual authored release pass is claimed. Exact representation comparison deliberately rejects a change in ordering even if it might describe an equivalent mesh.

## Handoff fixture integration

The installer handoff suite's synthetic report now declares matching synthetic baseline, backup-import, reload and saved-list witnesses, explicitly representing test data rather than a browser run. A new rehashed-report regression independently removes or changes each of the four witnesses and verifies handoff refusal. The previous fixture failed before this repair. The combined handoff, export panel and authored coverage suite passes 14/14; the reconstruction witness and browser verdict suites pass 15/15.

## Saved reconstruction thumbnail proof

The authored browser journey now reads the actual decoded PNG in the original
saved reconstruction row. After reloading and creating a distinct active
document, it reads the same saved row again. The two observations must have the
same digest, decoded dimensions and bounded encoded byte count. Browser blob
URLs are resolved inside their live document; URL identity alone is not
evidence. Historical diagnostic mode stays independent. The promoted browser
evidence now requires both observations in addition to the prior GLB
reconstruction coverage. Rehashed omission, changed digest and an oversized
preview are refused. Fourteen tests (24 assertions) passed in the verifier and
installer suite, including the independent SQLite decision table. These tests
used synthetic evidence and an isolated promotion checkout. An actual authored
Remodel browser run is still pending its release candidate.

Managed Chromium executed the same thumbnail witness against actual local blob
images encoded independently by Sharp. The test confirmed PNG decode, measured
dimensions and SHA-256, equal image bytes under different blob URLs and
rejection of a different image (`20261228T112909792Z-25349-7csvw4`).
This browser fixture did not run Remodel reconstruction or its native archive.

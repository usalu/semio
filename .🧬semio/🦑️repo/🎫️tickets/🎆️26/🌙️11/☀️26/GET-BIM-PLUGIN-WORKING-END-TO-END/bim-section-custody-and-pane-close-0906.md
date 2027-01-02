# BIM Section custody and pane-close integration

## Candidate-bound Section acceptance

The IFC fixture now places each wall’s geometric start at its local product origin and centers the extrusion profile on that footprint. This follows the selected native import fallback axis while retaining the authored world positions, GUIDs and all 70 cut intersections. The generated IFC SHA-256 is `d861805160fab783580580acf42f0d1c7faaadda490d371293d055255adefd38`. The independent STEP/SQLite validation follows the actual placement and profile references. [Fixture review](bim-section-pagination-fixture-review-0858.md)

The [scoped runner](bim-section-pagination-proof.ts) now imports its actual acceptance runner from a [read-only suite](bim-scoped-browser-suite.ts) that contains the existing standard browser scripts and five exact Section scenario inputs. The suite checks all file bytes, relative dependencies, directory entries and candidate runtime junctions, records its manifest digest, and removes its execution directory after the run. The acceptance child reads the exact captured scenario from that directory. Tests cover a mutable authored input, altered captured bytes, aborted capture and missing candidate receipts. This is supplementary evidence alongside the separately reviewed full Pages acceptance gate.

The [mounted scenario](bim-section-pagination-mounted.ts) restores Plan keyboard focus after export and checks that Shift+E changes the tool announcement before typing the cut. The [native snapshot oracle](bim-section-pagination-model.ts) rejects a pre-existing Section or Elevation and requires the authored Section to be the only vertical view present before trusting Outline results. It independently checks the resolved building, exact cut and depth, and compares all 70 mounted target IDs and selection in English and German once the candidate can run. [Selected candidate audit](bim-section-pending-candidate-scope-0906.md)

## Pane-close source

The combined [261-path successor](🗑️generated/bim-pane-disabled-boundary-source-close-evidence-successor/review.json) has SHA-256 `c104413b31479a77b8c186e4dc6cfad073c229153669abc620528e03c20bc3f6`. Run `20270101T090542219Z-98015-zyh7ct` read back all 261 expected preimages against the provisional 1739 tree. The three newly touched existing guest files also match frozen 1625. The provisional tree is mutable and the approved release still selects r09.

This successor includes an exact pending-close proof for the Worker control turn, a guest seam tied to the already-held native owner key, bounded owner-bound input and funded retirement, and separate Worker capabilities for exact terminal and later drained publication evidence. The capability gates remain disabled. The WIT ingress still rejects the event and no authentic native terminal or final census has been produced. [Close-control](bim-pane-close-control.md), [native fence seam](bim-pane-owned-fence-seam.md), [guest input custody](bim-pane-owner-custody.md)

Run `20270101T090634361Z-99014-fpw68j` passed **136 focused tests with 2,323 assertions** across 38 files. The preceding broad run hit the test framework’s five-second filesystem test deadline once while the host was under resource pressure. The suite now rejects missing dependencies before staging and uses a bounded 30-second integration-test deadline. The latest run completed in under two seconds. These results cover source, model and DOM-fixture checks.

## Release status

The r09 handoff, its workspace 7-of-254 Cargo child, the WIT declaration generation, and the standalone native fixture job were alive at 09:05 UTC and still waiting for machine capacity. The final candidate receipt and mounted bilingual Section result were absent. This work did not write the [GitHub Pages checkout](/Users/ueli/Documents/bim.semio-tech.com). Its latest full baseline verification read all 2,701 files in run `20270101T082005470Z-85562-0ju08b`. The release still needs the guarded build, packaged candidate, mounted and release evidence, and final placement in the Pages checkout.

# Descriptor provenance checkpoint

Read-only inspection at 18:46 UTC. The active resume log reports a native deliverable staged, then Cargo provenance build-record reads and a completed recheck of 1,374 retained files (16,325,911 bytes). Its latest lines have advanced to foreign-source and path-envelope admissions. Neither the staged-deliverable message nor the completed individual recheck proves receipt publication or final descriptor completion.

`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts:986–1006` stages the invocation receipt and build-directory ledger copy until its session closes. Lines 1635–1641 observe provenance before consuming the captured artifacts; lines 1651–1666 distinguish observation from publication. Thus interrupting before session closure cannot be assumed to preserve a complete reusable provenance receipt. After durable session publication, a canonical fresh-source invocation may validate and reuse retained compiler artifacts and receipts, but the inspected code does not establish a guaranteed cache hit when the source cut changes.

`browser-describe/🟦️.ts` defaults to `--snapshot-sources`; its explicit `--snapshot-root` selects a particular snapshot, not an already completed descriptor attempt. A fresh canonical restart should take a fresh snapshot and allow its normal provenance checks; do not bypass the live-source staging guard for an obsolete cut.

The exact observable post-session publication marker and the first obsolete WASI-phase log event were not established in this limited inspection. No cancellation, build or source edit was performed.

## Established checkpoint

The same-attempt descriptor-emitter report is the durable prerequisite checkpoint: `🖨️describe/🛠️emitter/🥾️prerequisite/🟦️.ts:66–70` reports complete only after the published prerequisite body returns; see emitter `🟦️.ts:95–106,179–215` and driver lines 299–310. The old attempt 6eb2069a-8066-46cd-b562-0ecbefc663eb logged complete/built at 18:47:50, followed by zero component units submitted. Its source cut differs at the declared export row, so it is unsuitable for current-source publication. This corrects the earlier statement that the marker was not established.

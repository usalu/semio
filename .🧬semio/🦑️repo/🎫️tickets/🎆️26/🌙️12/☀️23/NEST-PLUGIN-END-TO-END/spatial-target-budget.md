# Spatial target rebind scheduling

The 3D resident run now checks cancellation, deadline and available fuel before materializing a coalesced target preview, charges one fuel unit and yields before further solver work. If the turn cannot do work, the pending edit stays queued. An empty edit set now returns the committed snapshot directly without scanning its containers. Snapshot copying for a changed target remains synchronous inside its single unit.

The focused probe extracts the actual scheduling helper and target-preview function, runs the shared JSON cases against SQLite, and checks refusal, admission, empty-source identity and guarded changed-target behavior with stub host boundaries. It passed via the repo light tool runner. The existing spatial stock preview probe could not compile its unrelated dispatch extraction because its stub lacks the newly referenced editor command type; it does not exercise this change. Native/browser integration was not run.

## Follow-up preflight

The stock-preview harness was repaired with the current command enum stub and exercises both pin-adoption branches; its real filtering and SQLite join passed. The 3D source-closure preflight read 13 crates with zero refusals. The materialization helper and target-preview function compile in the focused stub harness; review of the run closure found no missing fields or inconsistent call sites. These checks do not typecheck the complete native crate or establish browser behavior.

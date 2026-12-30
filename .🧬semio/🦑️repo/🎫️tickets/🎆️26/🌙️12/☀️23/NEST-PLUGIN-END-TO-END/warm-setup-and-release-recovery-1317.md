# Resumable warm setup and release dependency recovery

Nest2D sheet fill now initializes its warm placement replay over several ToolRun turns. The versioned run reports a localized preparation stage, checks its turn budget and cancellation between placements, and reuses the same replay order as the synchronous constructor. Current reservations stay outside the eligible work set and authored placements stay fixed. Cold problem compilation and initial finalization still run within individual turns.

Nest3D now orders free warm bodies incrementally with the previous total order and drains one body per preparation unit. The independent Python fixture matched the previous ordering reference. The mixed-layout prune and some cold setup callbacks still run within individual turns.

The dedicated idle fill runs still own the mutating ToolRun lane. The framework admits one mutating run per document lane, and a retained command captures a point-in-time gesture without a live hold or rebind callback. The reviewed retained-command APIs also need explicit allocation and retirement for the dynamically owned solver. Fill Remaining during regular Nest still uses the existing synchronous path. These changes do not replace that path or remove the regular run.

## Verification

The standalone harness compiled the real planar engine and the extracted sheet fill, then passed the fixture’s four warm replay units and the synchronous-result comparison. Independent SQLite confirmed the expected warm work count. The prior planar eligibility, reservations, fixed-placement preservation, source fence, and fully allocated cases also passed. The spatial warm-order fixture passed the independent reference, and its repository regression is registered for native execution.

The full Nest source and manifest check reported zero units over budget after both changes. The 2D main crate is 259,481 of 262,144 source bytes and the spatial test host is 3,810 of 4,000 active lines. Rust syntax and diff whitespace checks passed. Native editor and browser execution remain unverified.

## Release recovery

The tracked release request entered graph discovery and terminated with exit 75 on an absent local-site proof schema. An exact relative TypeScript and JSON import scan identified five absent files across the two build owners. The files and the one additional receipt schema were recovered from a reachable replica after verifying each caller byte for byte and validating the peer SHA-256 values. The repeat scan found no missing exact relative imports within the repository build and OS plugin source roots.

A fresh supported Semio backend release request is active on session 26831. The prior request is terminal. No accepted current component or browser receipt has been produced, and no new build is staged in the Pages workspace.

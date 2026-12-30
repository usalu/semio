# Browser interaction acceptance audit

The existing nest-release/mount-smoke.mjs independently verifies provenance and checks the 2D and 3D inventory, Parts and Layout tabs, canvas and loaded Nest WebAssembly core. It does not exercise edits.

Source confirms selected 2D part and stock inspectors expose Quantity numeric inputs and commit on Enter or blur; 3D selected part and container Quantity inputs also commit on Enter or blur. 2D command catalogue exposes fill-remaining and 3D exposes nest-start. Their domain actions and controls are candidates for an end-to-end sequence.

The actual accessible DOM, initial example inventory, target selection affordances, solver control visibility and publication witnesses remain unverified. These depend on the fresh assembled candidate. Source component keys do not establish browser selectors or successful persistence. Because this audit must not launch a browser during release, no interaction script was claimed as executable. Inspect the fresh candidate with Playwright first, then implement selectors and assert the committed value after switching selection or remounting, and observe a solver progress or completion state before making a live edit.

# Coordinator status, 2026-11-28 18:05 CET

## Goal checklist

| Item | State |
|---|---|
| EN 1990 physical replay | **Green.** The sourcing-curation follow-up check is still queued. |
| EN 1995 unit ceiling | **Done.** |
| Main norm plugin workspace | **Green:** 42 members, 864 tests, 0 failures, run in bisected groups. inspector-forms is 19/19 and panels-inspection passes. |
| Components on the content-addressed layout | **Eurocode published** (13:59). **Structural** built, 1 component staged, 11 stages with 0 failures, publishing now. Then Materials and Base, then the Energy rerun. |
| 15-route sweep | After the 5 components. |
| Nested workspaces | din16798 **green**. en1999 is in its full test run. 13 more are queued one at a time, with en1990 last. |
| Unit ceilings | Audit found 28 norm units over budget. Stopgap declarations are in; grouped `Mutations` dispatch (the root fix) is being implemented. |

## Fixed since noon

- **Preparation outage.** Another session added a schema `generate` recipe that never published custody, so every cargo run failed with ENOENT. The recipe now observes its inputs and outputs, and the error names the recipe.
- **Fault notices.** Two-segment `mutation.*` codes had been added to the norm app table, which made `describe()` panic for every norm component. They were removed, and a test guards the grammar.
- **Cache GC:**
  - A stale-target collector freed 15.2 GiB in the rust image.
  - Lane-pinning is fixed.
  - Pressure eviction was tried and reverted after it deleted a live build's unit. Live lanes are now fully protected, with a real-cargo concurrency test.
- **Lean profile.** All 5 norm components are on it.
- **Hub carves.** The norm, energy and eurocode-materials hubs are carved. en1991 diff is carved into 5 crates (544–842 MiB).
- **Main workspace fixes:**
  - The JSON cursor quotes the ready phase correctly.
  - Projection is discarded on cancel.
  - Terminal admission is released once.
  - Unplaced tree rows are retired.
- **Nested drivers.** Rebuilt as a durable root script after a peer deleted `🗑️generated`. The gate is fixed and then removed.
- **Demo-case integrity.** A shared law and repaired vectors across all 15 families. en1998 is green.

## Anticipated

- Framework churn by other sessions (about 8 breaks so far).
- The rust image filling up under concurrent builds.
- Grouped dispatch is a large derive change. Every mutations crate must be converted at once.

## Estimate

About 6–10 h. Structural is nearly done; Materials, Base and Energy take about 1–1.5 h each, then the sweep. The nested suites take 30–120 min each, so 13 left is the long pole. Grouped dispatch runs in parallel, but en1993's declaration already unblocks publication.

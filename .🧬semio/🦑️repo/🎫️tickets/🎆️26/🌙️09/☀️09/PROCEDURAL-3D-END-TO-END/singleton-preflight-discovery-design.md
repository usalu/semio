# Singleton preflight discovery design

Reuse one explicit component workspace discovery result for the full plan and singleton projections in the serial launcher. Add an optional readonly workspace inventory to the canonical componentPassPlanV1 function, defaulting to fresh discovery. Preserve unknown-ID rejection, owner indexing, filtering, and native plan admission in that function. Continue fresh discovery for execution-time requirePlan and driver checks; the preflight inventory is not build authority.

Verify fresh and explicit discovery produce identical full and singleton plans on a small Cargo fixture, preserve pass IDs and order, and reject unknown IDs. Retain the serial owner coverage and mismatch checks.

## Scoped implementation

The canonical planner accepts an explicit discovery inventory while retaining fresh discovery by default. The Generation3D serial launcher shares a single inventory only across its initial full and singleton preflight projections. Its live plan rechecks, singleton driver preparations, source cut, and final verification are unchanged.

Changed files:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts`
- `generation3d-component-launch.ts`
- `generation3d-component-launch.test.ts`
- `singleton-preflight-discovery-design.md`

The focused fixture and live catalog checks are pending a small managed test grant.

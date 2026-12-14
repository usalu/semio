# Native 0026 snapshot lock roster

The native playground supplies selected plugin IDs and its native host Cargo manifest to withPlaygroundRunSourceV1 (playground/🟦️.ts:588–609). captureComponentRunSourceV1 (plugin/🏗️build/🧩️driver-stages/🟦️.ts:159–168) prepares those owners and reconciles the captured live and staged plans. componentPassPlanV1 (repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts:57–92) selects discovered workspaces by exact component IDs.

The all-workspace roster is an intentional uncertainty fallback: driver-stages/🟦️.ts:113–125 catches staged plan failure; driver-stages/📸️plan/🧭️closure/🟦️.ts:12–20 falls back for missing, empty, or dependent plans; checkout-snapshot/🔒️lock-settle/🟦️.ts:20–48 returns every captured locked workspace if any selected manifest, owner or lock cannot be proven. Settlement is on the private staging tree, before sealing (lock-settle:11–12, 131–169), not a live lockfile edit.

Recommendation: instrument the existing selection/fallback result with exact reason and offending manifest during the same captured-tree pass, then repair the specific ownership proof. Do not select only live-plan roots: captured selection may differ during concurrent edits. Retain the union of live and captured plans, descriptor emitter and native host, owner checks, and fallback on uncertainty. The present run does not expose which guard triggered; this audit cannot establish that WFC or Procedural are safely excluded from its actual captured plan. No compiler or lockfile modification was performed.

## Implemented diagnostic

The staged-plan and scoped lock owners now emit `Cargo snapshot lock scope fallback: <code>` through the existing event channel. Codes identify stage-plan-failed, stage-plan-missing, plan-empty, plan-dependent, selection-empty, manifest-invalid, owner-invalid, owner-unlocked and owner-resolution-failed without exception or path content. The staged-plan catch and each existing owner proof retain the same full-roster decision. The schema defines the closed code set.

The independent Python/Ajv neutral cases failed on missing codes before implementation and passed afterward. Enrolled light Bun ran all 12 preexisting-plus-new lock-settlement tests and all 4 run-source tests; a subsequent added event-propagation test also passed. No Cargo build was run. Existing sealed Native 0026 cannot report this newer diagnostic, so its original cause remains unproven.

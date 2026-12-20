# Readiness Restart Observation

At 2026-12-20 16:15:28 UTC, `repo fleet mesh call g1-m12 log` reported that the readiness role restarted after relevant code changed, including the native-build admission module. At 16:15:36 it was discovering readiness project scopes. The worker view still showed attempt 13 at repo-mcp with the earlier missing-export error, so the result of the restarted role was not yet known. The replica daemon continued running and reported `resynced: true`.

The current native-build implementation declares `readCargoArtifactAuthoredPlanV1` at top level, and the TypeScript package re-exports it. This confirms the live source state but not the contents of the previously failed captured generation. Do not treat the preceding error as fixed until a fresh readiness attempt completes and `repo fleet why-not-ready g1-m12` reports ready.

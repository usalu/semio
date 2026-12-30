# Package dependency graph verification

[Dependency sources](project-dependencies.md) and [duration sources](codebase-duration-observations.md) describe the inputs. The shared kernel resolves package links, groups strongly connected components and computes rebuild paths. The web inspector distinguishes measured durations, projected rebuilds and live readiness. Cycle members remain inspectable.

## Live snapshot

Graphlib independently checked 5,840 packages and 17,985 unique edges in 5,643 components. There were 213 packages in cycles. Of 275 packages with measured durations, 88 had sufficient history for complete estimates. The longest measured chain had 15 packages. There was no active ETA during this check. Estimates assume independent branches run in parallel and exclude queue and repair delays.

## Checks

- All 41 targeted Rust tests passed. Language-independent cases include dag-cases.json and dependencies-cases.json. The reference checks used dependency-check.py, check-duration-reference.cjs and graph-oracle.cjs.
- verify-codebase.cjs and verify-dag.cjs exercised authenticated responses, cache controls, package navigation, selection, comparison, filters and German mobile layout. The in-app browser showed a selection with ten visible packages and nine links.
- codebase-pty.py and verify-critical.py passed against the terminal and headless views.
- The rebuilt iOS app launched in Simulator. validate-dag.swift checked the live package set and reverse links. Android changes remain unverified without a JDK and Android SDK.
- Worker presence sampling spans branches. Remote workers were left running. A terminal build fix removed unavailable plane_fed calls where the caller already refreshes the projection.

The local preview uses the active ticket's worker and build directory. Retain the runtime while the preview is in use.

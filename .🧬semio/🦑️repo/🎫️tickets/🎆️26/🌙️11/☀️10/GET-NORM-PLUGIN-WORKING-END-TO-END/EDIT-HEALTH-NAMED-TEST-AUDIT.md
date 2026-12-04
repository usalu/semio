# Named Test Edit Health Audit

## Observed behavior

The generated logs `codex-dec4-en1992-editor-authority-exact-local.log` and `codex-dec4-window-capture-quoted-birth-signed.log` show a wait on g1-m07's two remote-operation test diagnostics. The former explicitly reports the full 120-second timeout and then snapshot capture; the latter records the start of the same wait, not its completion. These are historical logs, not evidence that the origin remains broken now.

## Existing boundary

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules`.

- `📚️library/🏗️build/📸️snapshot/🚪️door/🟦️.ts:39` waits before root snapshot capture and passes non-option arguments. `📚️library/🏗️build/⌨️command/🏃️invocation/🟦️.ts:9` has the equivalent owned-invocation gate. The inherited marker prevents a repeated child wait.
- `🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts:19` implements fix exemption, not relevance filtering: if any named file or folder contains any file in a lane, the entire lane is removed. Disjoint paths leave the lane untouched. This can hide other failures in the same lane.
- `🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts:73` selects every fresh broken lane, and `:125` polls until clean, cancelled, or timeout; it continues after timeout. Policy `🤝️shared-worktree/🔁️replica/🚒️edit-health/🧬️schema/🔣️.json:12` specifies stale 180 s, maximum wait 120 s, poll 5 s, and includes `test-file`. `SEMIO_EDIT_HEALTH=off` skips all waiting, not a supported scoped selection.
- `🤝️shared-worktree/🔁️replica/🚒️edit-health/🔌️adapters/🟦️.ts:16` states TypeScript broken files are diagnostics and declaration drift files; they are not a complete list of changed causes. `foldEditLaneV1` caps files at 20 (`🚒️edit-health/🟦️.ts:59`). Therefore a disjoint diagnostic list alone cannot prove a test is unaffected.
- `📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts:9` already computes named tests, resolved import closure, and member directories for the snapshot; this is not passed to edit health. Its documented known-source scope does not itself establish that dynamic imports, runtime reads outside the member directory, generated/configuration inputs, or truncated health diagnostics are complete.

## Narrow, fail-safe direction

Do not invert the current fix predicate or filter on exact named files: imports and shared test configuration can make a disjoint diagnostic relevant, and the health files are capped. For an exact, resolved named-test invocation only, share a typed scope/proof from an authoritative runner input resolver; defer when a broken diagnostic intersects that complete source/fixture/configuration scope, and also defer when resolution, dynamic/runtime dependencies, test selection, path normalization, or record completeness is uncertain. This requires recording complete causal changed paths (or a completeness flag with conservative fallback), not just up to 20 diagnostics. Keep the existing global behavior for affected selection, unknown flags/paths, non-test-file operations, and any unproven case. Preserve the fix exemption deliberately and separately, cancellation, timeout, and child marker.

Add language-agnostic cases for isolated exact tests, direct/transitive shared imports, fixture/configuration use, affected or unresolved selection, truncated or empty diagnostic lists, multiple failures in one lane, cross-platform paths, cancellation and timeout. Compare closure results with an independent third-party resolver on suitable static fixtures. No runtime edits or tests were performed for this audit.

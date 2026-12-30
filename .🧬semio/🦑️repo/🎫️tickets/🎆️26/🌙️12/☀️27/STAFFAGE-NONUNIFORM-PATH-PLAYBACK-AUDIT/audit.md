# Nonuniform path playback design

## Current execution paths

- `🎯️targets/⚛️react/🔨️modules/🧪️playground/🚶️movement/🟦️.ts` samples a smooth curve into cumulative arc lengths. `segmentAt` maps `(time-start)/duration` linearly to distance; `positionAt` and `headingAt` derive the route point and tangent. Average speed only sets total duration.
- `🎞️timeline/🟦️.ts` independently maps phase fractions to time windows and computes `routeQuery` clip time via each clip's speed and offset. Therefore a clip's idle and acceleration affect the animated bones but not distance along the path.
- 2D stage `🖼️stage/🟦️.tsx` uses `positionAt`/`headingAt`; placed figure animation uses the timeline route query. The 3D playground uses the same helpers for interactive projection (`🧊️model/🟦️.tsx`) but constructs its animated scene in `🧊️model/🧩️compose/🟦️.ts`, which assigns vertex times by linear distance fraction and samples `positionAt`/`headingAt`. Its `plant` logic strips authored root translation to avoid applying root motion twice.
- Planar SVG/PDF/PNG and animation share `📤️export/🟦️.ts` and `🎞️animation/🟦️.ts`; CAD uses `📤️export/📐️cad/🟦️.ts`. These sample position, heading and `routeQuery` separately. Composed 3D GLB/FBX/JSON derive from the same composed model, so fixing only stage CSS or the 2D clock leaves downloads inconsistent.

## Proposed shared contract

Define a language-neutral authored locomotion profile that provides signed relative distance as a function of clip time, with units, interpolation, cycle displacement and explicit stationary intervals. Author it from the same motion source as wheel/foot keys; where trajectories are non-monotone, define whether reverse travel is supported rather than silently sorting or taking absolute values. A single pure route playback evaluator takes the asset/profile, placement, path and absolute timeline time and returns clip id/time, cumulative path distance, position, tangent/heading, and state. All 2D, 3D and export consumers read that one result. Preserve the authored profile under speed scaling by scaling both clip time and its derivative together; include speed, offset, hold, loop, start and phase transitions in the contract.

Current phase anchors are fractions of distance, not inherently time. Resolve the distance-to-time inverse against the current profile, preserving stationary plateaus with an explicit boundary rule; reject or explicitly model impossible anchors and nonmonotone profiles. Do not silently use uniform travel when metadata is missing: expose a named policy for manually specified path timing, and preserve the existing free/manual choice. At phase changes carry forward actual cumulative distance without a positional jump, use phase-local time/offset explicitly, and preserve end holds. Ensure planted/root displacement is removed exactly once; align skeleton animation and route movement, including reverse and heading across corners.

For 3D composition replace `vertex.distance/total` timestamp generation with the profile's timing and include profile keys, clip/phase boundaries, path tangent changes and sufficient adaptive samples for curved routes and nonlinear easing. Use quaternion interpolation and preserve a documented spatial/temporal tolerance; do not rely on linearly interpolating sparse endpoints for an accelerating curve. Include the profile and derived timing in cache keys and shared URL/storage schema. Apply identical sampled semantics to still and animation exports and avoid changing source-authored motion or export completeness.

## Differential fixtures

1. City Car `drive-by`: authored keys at 0, 0.8, 2.8 and 4.8 s: stationary first 0.8 s, acceleration then cruise. Assert path distance unchanged throughout idle and wheel angle matches traveled arc length at boundaries and intermediate times; compare 2D, 3D, SVG/CAD stills, GLB and FBX decoded at identical times.
2. City Bus `depart`: keys 0, 2, 4, 5, 9 and 11 s. Assert kneeling/doors while stationary, then acceleration and travel without positional discontinuity; compare independent reader samples and planted root to avoid double translation.
3. Constant-speed cyclist cycle (`inPlaceVelocity.forwardMS` ≈ 4.272566): loop over multiple cycles, rate change, offset and phase switch; verify wheel/crank phase against distance and no regression of constant-speed behavior.
4. A synthetic curved two-segment route with an authored stop and transition: test before/at/after each phase boundary, a waypoint corner, pause/hold, reverse or explicit refusal, and zero-length path. Compare portable language-agnostic expected distances and independent GLB/FBX sampling oracle with bounds on interpolation error.

This is a design audit, not a measured performance or full correctness proof. It makes no production changes and ran no build.

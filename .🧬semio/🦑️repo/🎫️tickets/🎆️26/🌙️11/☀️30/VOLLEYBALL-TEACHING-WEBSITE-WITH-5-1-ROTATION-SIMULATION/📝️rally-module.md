# 📝️ Rally module

Owner: `🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/` (sub-modules `📋️clips`, `🧭️match`, `🗺️plan`, `📜️decide`, `🏃️motion`, `🎭️choreograph`, `💾️store`), schema `🧬️schema/🎬️match/{🔣️.json,🟦️.ts}`, tests `🧪️tests/🎬️rally/{🟦️.ts,🐍️.py,🥒️.feature}`, fixtures `🧫️fixtures/🎬️rally` and `🧫️fixtures/🎬️rally-choreo`. Exported by the package barrel `@teaching/volleyball`.

## Public API

- Commands: `StartMatch {id?, discipline, system, ourRole, startRotation, opponentRotation?, serving: us|them, bestOf?, seed?, at?}`, `PlayRally {choices: {serveTechnique?, receptionQuality? perfect|good|poor, setChoice? outside|quick|opposite|pipe|back-row, attackOutcome kill|blocked|dug|error|ace|serve-error, winner us|them}, at?}`. Undo is not an event.
- Events (envelope `{v:1, id, seq, at, type, payload}`): `MatchStarted, SetStarted, RallyStarted {rally,set,server,choices(resolved),plan}, ContactMade {rally,index,player,technique,t,at}, BallCrossedNet, BallLanded, PointAwarded, SideOut, Rotated, SidesSwitched {reason: points|set}, SetWon, MatchWon`. `home` is us and always plays at x < 0.
- `decide(state, command) → MatchEvent[]` (pure, throws `RangeError` for an illegal command or an outcome that contradicts the winner: ace/blocked/error are won by the server, kill/serve-error by the receiver, dug by either), `apply`, `evolve`, `project(events)`, `pointBodies(state, winner, rally)`, `commandsOf(events)`.
- Projections: `scoreOf`, `rotationsOf`, `servingPlayer`, `serverRole`, `rolesOnCourt`, `zonesOf`, `projectPlayerView(state, role)` (via `rotation.playerView`), `rulesOf`.
- `planRally(state, choices) → {plan, choices}`; `choreograph(state, plan, seed, {signal, progress}) → Timeline` (and `choreographDetailed` with `Diagnostics`: lateness per player, contact times). `state` is the state before the rally; the plan is the one stored in `RallyStarted`.
- Store: `createMatchStore(LogStorage, key?, clock?)` with `dispatch, undo, reset, replay(upToSeq), hash, load(hash), subscribe`; `memoryLogStorage()`, `localLogStorage(webStorage)`, `encodeHash/decodeHash` (base64url of the commands that rebuild the log).
- Contract with the staffage clips: `📋️clips` (`CLIPS`: duration, release, takeoff, contact time and forward reach of every clip; `contactAnchor`, `rootFor`, `anchorIdOf` mapping a technique to `contact-hands`, `contact-platform` or `contact-hitting-hand`). Players stay at `position.y = 0`; the clip supplies every jump. A key at the contact time carries `clipTimeS = contactS`.

## Rules implemented

Rally point scoring; indoor best of 5 to 25, deciding set 15; beach best of 3 to 21, deciding set 15; win by 2; side-out rotates the winner one zone clockwise (beach: the partner serves); zone 1 serves (the middle blocker, not the libero); sides switch after every set, in the deciding indoor set at 8, on the beach every 7 points (5 in the deciding set); first server of set n alternates (set 1 first server, set 2 the other, ...). FIVB 2025-2028 rule 7.4: the receiving team is checked in rotational order, the serving team only for its half (`serveViolations`).

## Choreography

Rally flow: serve (technique from the catalog, toss from the server's hand, jump serves with a run-up behind the end line), reception by a passer (forearm pass to the setter target; quality moves the target; poor forces a high outside set), set (technique per choice), attack with a run-up and take-off at the clip's `takeoffS`, block of the defending front row (two blockers indoor, one on the beach) timed to the ball, dig and one counter-attack after `dug`, floor misses as sprawls. Every flight is solved with `solveLaunch` and checked with `simulate`; a flight across the net is slowed until it clears by 15 cm. After the point winners celebrate and every player walks to the start formation of the next rally (rotation applied, libero swap via the bench, sides switch as a walk around the net post). Kinematics: trapezoid speed profiles, 5.6 m/s, 6.5/8 m/s², corners rounded; a player that cannot make a goal arrives late and the lateness is measured (zero in all tests).

## Tests (`npx vitest run` equivalent: `node node_modules/vitest/vitest.mjs run --configLoader native --config 🎓️teaching/🏐️volleyball/🧪️tests/🎚️config/🟦️.ts`)

25 tests in `🎬️rally` green, whole volleyball suite 300 tests green, `tsc --noEmit` clean.
- Python oracle (`.venv/bin/python 🧪️tests/🎬️rally/🐍️.py [--check]`): independent ring simulation, 60 seeded matches (about 6000 rallies, indoor 5/3/1 and beach 3/1) equal the TypeScript events, score, sets, rotations, server and switch counts after every rally. numpy and shapely recompute speed, acceleration, own-half containment and net clearance of 5 dumped rallies; the TypeScript numbers must agree (the dump is checked against the current choreography; regenerate with `VOLLEYBALL_WRITE_FIXTURES=1`, then run the oracle).
- Invariants over 44 seeded rallies (30 indoor over all rotations, outcomes, set choices, serves and qualities; 12 beach; set point; side switch): valid Timeline, keys at 30 Hz or finer, contacts on the anchor within 15 cm and one frame (in fact exact), speed ≤ 6 m/s, acceleration ≤ 14 m/s² (finite differences), no lateness, own half until landing, legal start formation (receiving team `overlapViolations`, serving team `serveViolations`), last frame equals the next start formation, net clearance ≥ 15 cm, landing equals `BallLanded`, determinism per seed, cancellation and progress.
- Events validated against `🧬️schema/🎬️match/🔣️.json` with ajv (test only); the oracle is registered as `volleyball-numpy-shapely-rally` in `🔮️oracles/🔣️.json`.

## Notes and limits

- Timeline carries 14 players indoor (7 per team, the off-court one waits in the libero zone), 4 on the beach.
- The physical side switch ends the timeline on the swapped ends; the next rally is again normalised to `home` at x < 0 (a renderer may turn the camera by 180 degrees at the boundary).
- The clip table in `📋️clips` is the authoring contract for the staffage clips (contact time, take-off, reach); the real clips must match it.
- Plan physics runs inside `decide` (about 10-50 ms per rally); `evolve` and replay never run physics.

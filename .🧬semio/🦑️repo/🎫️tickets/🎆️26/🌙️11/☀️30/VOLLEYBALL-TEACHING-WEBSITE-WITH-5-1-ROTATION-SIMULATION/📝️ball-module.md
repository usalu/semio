# 📝️ Ball module

Owner: `🎓️teaching/🏐️volleyball/🔨️modules/🏐️ball/🟦️.ts` (plus `📐️units`, schema `🧬️schema/🏐️ball`, catalog `🗂️catalog/🏐️balls`, package `@teaching/volleyball`).

## Public API (also re-exported by the barrel)

- Units: `Vec3 {x,y,z}`, `vec add sub scale addScaled dot cross norm normalize distance lerp clamp smoothstep radians rps seededRandom solveLinear`, `GRAVITY 9.80665`, `AIR_DENSITY 1.204`, `KINEMATIC_VISCOSITY 1.516e-5`, `ZERO`, `UP`. Frame (the canonical frame of the subject, see the README): metres, origin at the court centre on the floor, x along the court toward the opponent (net plane x = 0), y up (floor y = 0), z to the right of a player facing the net.
- Models: `BALLS['fivb-indoor'|'fivb-beach']: BallModel`, `BALL_SPECS`, `ballModel(spec)`.
- State: `createBall(position, velocity, angularVelocity=ZERO, wake=createWake(0), time=0): BallState`, `createWake(seed): Wake`. `BallState {time, position, velocity, angularVelocity (rad/s), wake {seed, phase1, phase2, vertical}}`.
- Environment: `FlightEnvironment {ball, airDensity?, kinematicViscosity?, gravity?, wind?}`; `NetGeometry {netHeightM, halfWidthM (along z), netX=0, antennaHeightM=0.8, bandM=1, restitution=0.15}`.
- Flight: `simulate(start, env, {duration, dt=0.002, surface?: 'floor'|'sand'|ContactModel, net?, netContact?: 'deflect'|'stop'|'pass', maxBounces=1, signal?, progress?}): Trajectory {samples, events, end}`; events `net {time, position, clearanceM, result: over|net|antenna|outside}`, `bounce {time, position, speed, surface}`, `rest`. `stepBall`, `accelerationOf`, `sampleBall(trajectory, t)` (cubic Hermite), `sampleTimeline(trajectory, times | {from,to,step})`, `simulateBatch(jobs, {signal, progress(done,total)})` (time-sliced, rejects with the abort reason).
- Inverse: `solveLaunch({from, to, spin, env, flightTime | apexHeight, wake?, dt?, toleranceM=0.002, maxIterations=40, signal?}) -> {velocity, flightTime, apexHeight, errorM, iterations, converged}`. `apexHeight` must exceed both end heights; use `flightTime` for flat or descending shots (spikes).
- Physics helpers: `dragCoefficient(Re, model)`, `liftCoefficient(S, model)`, `floatAttenuation(S, model)`, `mechanicalEnergy(state, env)`, `magnusDirection(ω, v)`, `speedOf`.

## Physical model

`(m + ρV/2) a = (m - ρV) g + F_drag + F_magnus + F_float`, wind constant, `v = velocity - wind`.

- Drag `-½ρA Cd(Re) |v| v`, Cd 0.47 below Re 2.5e5, smoothstep in log Re to 0.2 at 3.5e5 (Achenbach 1972; Mehta & Pallis 2001; ranges from the brief).
- Magnus `½ρA CL |v| (ω̂ × v)`, `CL = S/(2.022 S + 0.981)`, `S = r|ω|/|v|` (form after Bray & Kerwin 2003, a soccer-ball fit; used as the cited volleyball approximation, to be confirmed against volleyball wind-tunnel data).
- Float (knuckle): lateral force `½ρA s² Cf/(1+(S/0.03)²)(sin φ1 e1 + κ sin φ2 e2)`, Cf 0.30 indoor / 0.35 beach, St 0.02, frequency ratio golden; phases and κ from `createWake(seed)` (mulberry32), integrated as state, so replays are bit-identical. Calibrated (Asai & Kamemoto 2011; Hong & Asai 2014 qualitatively): 24 seeds drift 0.08-1 m over 9 m of a float serve.
- Spin decay `dω/dt = -k ω|ω|`, `k = 3πρ cs r³/(4m)`, cs 0.02 (about 2 %/s at 100 rad/s; calibrated, Watts & Ferrer 1987 order of magnitude).
- Impact: normal restitution (floor 0.72 / 0.62 indoor / beach; sand 0.12), Coulomb friction with the sticking limit for a thin shell (I = 2/3 m r²), sand contact plane 12 mm below the surface; rest below 0.25 m/s rebound.
- Ball catalog: FIVB indoor mass 260-280 g (270), circumference 65-67 cm (66), pressure 0.30-0.325 kgf/cm2; beach 260-280 g, 66-68 cm (67), 0.175-0.225 kgf/cm2. Every value has kind and source; floor/sand/float coefficients are `calibrated`.

## Tests (`🧪️tests/🏐️ball-flight`)

Oracle `🐍️.py` (scipy `solve_ivp` DOP853 rtol 1e-10 + numpy, venv at repo root) writes 22 seeded cases (float, topspin, jump serve, high set, spike, sky-ball, beach wind) to `🧫️fixtures/🏐️ball-flight/🔣️.json`; the TS test compares position within 1 micrometre, velocity and spin within 1e-4 (observed worst position error ~1e-7 m). Invariants: no-drag parabola (1e-9), energy monotone, topspin short and backspin long, Magnus along ω×v, drag crisis monotone, seeded float repeatable, RK4 order, Hermite sampling, floor/sand impacts, net result classification, 8 solveLaunch round trips (all within 1 cm; mostly < 2 mm), cancellation. Result: 55 tests green with `npx vitest run` in the package and `npx tsc --noEmit` clean (the `repo` build tools were unavailable as MCP tools in this session; `repo test-file` was started in the background, see below).

The Python oracle's deps were installed with `uv sync --frozen --group test`; the oracle now validates the catalog against the schema with jsonschema 4.26 on every run. Fixtures were regenerated in the canonical frame (launches are drawn in a draw frame and mapped by `frame`).

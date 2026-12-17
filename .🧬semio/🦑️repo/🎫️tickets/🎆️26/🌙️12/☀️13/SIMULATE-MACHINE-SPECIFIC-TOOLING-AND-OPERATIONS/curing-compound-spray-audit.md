# Curing Compound Spray

The installed Curing System currently models its spray capability as a solid box attachment. Its authored settings are spray width and depth, target film thickness, application delay, and errors outside 600–7,200 seconds. Its description requires the surface to be ready after bleeding. The neutral model records a metered wet membrane on a selected certified fresh-concrete top face. The stock solid and its volume are left alone. Its nozzle geometry, fan angle, flow, traverse and transfer efficiency are explicit illustrative settings.

One supported pass uses a fixed +Y traverse and a flat fan of known standoff and angle. The resulting footprint must fit the top face, match the commanded width and dose, and remain within the installed travel. An explicitly observed ready surface is required, in addition to the declared application delay. The planner tests conservative closed envelopes for the moving nozzle, appliance and spray, and refuses positive-area overlap with a known applied coat while allowing exact seams. Moisture retention, cured strength, fluid dynamics and real overspray remain outside this geometric and metering model.

The 15-case neutral corpus passed the standalone Rust planner and an independent Three.js oracle. The oracle ray-intersects the stock plane with the nozzle fan and verifies the resolved footprint, liquid draw, delivered wet volume, translation, ready-surface and timing refusal, fit, film dose and live obstructions. It reports 1 m², 5 s, 0.00025 m³ drawn and 0.0002 m³ deposited for the nominal simulated pass.

The mounted capability, B-Rep identity/state transitions, editor and archive remain pending.

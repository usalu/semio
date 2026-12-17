# IFC Growth Fallback Control

The TypeScript admission broker captures its growth policy when started. For a unit whose own predicted need exceeds its parent grant, it asks the host capacity gate for the difference and awaits the configured 900,000 ms, with a 30,000 ms grace guard and periodic progress. A real grant can arrive earlier when host capacity changes. `repo capacity` exposes status and new runs, not a supported command to shorten this existing request or force its fallback.

After a timeout, the broker may clear a parent-memory refusal and admit a non-strict, non-fleet unit serially against the existing grant; strict native/wasm finals and fleet-only placement do not take that branch, and remaining warden and available-memory checks still govern admission. The separate 30-second overhead-only path applies when the unit fits the grant but driver overhead does not. The 90-second queue stall rescue is downstream of the initial growth await and is not an external interruption of it. The applicable outcome remains dependent on the live unit's exact flags, placement, cancellation and broker state.

No documented live normal-route knob was identified to shorten this request without restarting or altering authority. No policy, process, grant or floor was changed.

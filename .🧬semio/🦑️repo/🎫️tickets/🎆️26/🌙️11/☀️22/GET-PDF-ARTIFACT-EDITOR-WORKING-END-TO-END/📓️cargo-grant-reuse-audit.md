# Cargo Grant Reuse Audit

The native admission broker binds incremental grant growth to a unit entry and returns that growth when the entry completes or leaves. Growth is requested from authenticated parent capacity, constrained by host floor and reserve, and the broker can run a suitable unit serially if wider growth is unavailable. The observed per-unit rebooking is consistent with that ownership.

No supported in-flight option was identified to keep that growth across units while preserving the existing grant contract. Launch-time environment and parallel settings do not safely change the already running cut. Continuing the live one-job build while competing work settles preserves its managed guard and completed work. No running process, grant, policy or build was changed.

# Many-instance surface picking

The warm benchmark uses the existing wall fixture, 1,000 mesh records and 20,000 transformed instances (only 200 in the ray's row), 80 warmups and 120 timed calls. Before the change the median was 4.19 ms and p95 10.58 ms (receipt 20261226T191511565Z-60908-4igbgk). Afterward a separate run measured median 0.76 ms and p95 1.36 ms (receipt 20261226T191659374Z-93991-6dhk9h). These are local Bun measurements, not browser frame guarantees; host contention differed between runs.

The helper now reuses position, scale and quaternion scratch objects within each call, avoids per-instance default arrays and builds the ID map without a temporary pair array. It retains a fresh map on every call, so the result does not rely on mesh-array identity or immutability. Triangle, bounds, distance and section logic are unchanged.

The existing 12 plain-vector fixture cases and an independent Three Raycaster oracle for 64 seeded scenes with rotations, nonuniform and reflected scale, disabled and provisional instances, and three section settings passed, receipt 20261226T191652388Z-91725-nubwjm. The generated deterministic input vector, oracle test, and benchmark script are in this ticket.

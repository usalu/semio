# Render Spawn Wake

A surface render admitted spawn-job effects to the per-instance queue without waking the existing serialized typed-operation driver. A render-only job could remain queued after the command driver had finished. The render now wakes that driver when it admits a spawn, and an active driver records a coalesced pending wake so that an already-ending drain cannot lose it. The existing instance liveness gate and job-id deduplication remain authoritative.

The language-neutral render cases are checked independently with SQLite. The regression initially failed with one expected wake and zero observed. The focused Bun suite now reports 11 pass, 0 fail, 69 assertions; it includes a real queue admission/deduplication path, a wake concurrent with an active drain, and a retired instance. This does not establish the cause of the current FEM solve, whose browser trace already shows job starts. Managed Worker output was not regenerated.

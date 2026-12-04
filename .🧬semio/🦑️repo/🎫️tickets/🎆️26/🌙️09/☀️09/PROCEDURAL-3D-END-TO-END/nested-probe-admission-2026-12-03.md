# Nested Probe Admission

The active proc-macro2 probe scheduler (PID 59551) is waiting for a native broker verdict before rustc. A sample showed `scheduled → admit_with_retries → await_admission → Broker.verdict → recv_timeout`; its socket was open. The build-script run holds a unit-cache compile slot, and its descendants disable those cache slots; this does not establish that it holds a native broker admission. The two observed jobserver FIFOs were distinct.

The live broker log identifies the actual observed hold: host warden guard with approximately 2926 MB available, for a 256 MB estimate. The host was under physical memory and swap pressure. No recursive native admission deadlock was proven, so no admission or CPU limits were bypassed.

Generic artifact brokers did not publish unit wait rows to capacity status, unlike component-pass brokers. The generic broker now connects the same existing publisher. This affects new broker invocations, not the already-running process. Existing admission wait tests passed (9 tests), including publication lifecycle and English/German fixture comparison against the independent Python oracle.

# Cargo Growth Parent Admission

The host-capacity Cargo path configured its scheduler before the granted child had been prepared. The scheduler's native growth client consequently captured no parent grant, and observed growth requests were labeled `unit-growth` rather than attached to the physical Cargo reservation.

The granted receipt now exposes preparation through the existing checked child scope. The Cargo branch prepares the actual command before scheduler configuration and retires its receipt on preparation failure. The original admitted launch, child status, observation and settlement path remain responsible for execution. The gate's existing physical-reservation test now checks the prepared command's grant and plan before exercising the real child and settlement.

The focused `cargo-parent.test.ts` regression was red before the change and passed afterwards (one test, five assertions); it checks source ordering and the failure retirement path. The extended Rust physical-reservation test has not been run: native compilation was explicitly withheld while the coordinator's builds are active. A compiler-backed test is still required.

Retry requires further work: `scheduler::prepare` reuses a session broker, whose native growth client captures the first attempt's parent. A retry may receive a new grant but retain that earlier broker. The public broker stats and growth-wait counts do not establish that accepted connections have drained, and dropping the broker joins its listener but not individual connection threads. No speculative teardown or fabricated grant was added. A retry fix needs an owned attempt lifecycle that can prove broker quiescence and rebind the actual new grant.

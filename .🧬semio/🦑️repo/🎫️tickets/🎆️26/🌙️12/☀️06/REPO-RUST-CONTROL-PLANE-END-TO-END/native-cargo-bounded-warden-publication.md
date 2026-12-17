# Bounded Warden disk reads in native Cargo

Native Cargo placement used a separate unbounded read of the Warden disk publication, followed by a field lookup. The old Rust path accepted a schema-invalid report with an extra member and accepted valid JSON after reading more than 4 MiB of padding. Both defects reproduced in `20261217T080804895Z-39881-zk9l7y`.

Cargo now uses the canonical disk admission reader for a single bounded publication attempt. It reads through the original Workspace descriptor, enforces the closed report schema, and applies the same 30-second freshness window to past and future timestamps. The retrying reader for capacity status continues to handle publication replacement through its existing path. Cargo does not wait on that retry loop while holding its lane catalogue claim.

The source-linked Cargo observation, canonical reader, filesystem Workspace and production test passed all seven neutral cases at 256 MB in `20261217T080943595Z-41418-jlvhvg`. Ajv and independent length and freshness checks matched all seven in `20261217T080956874Z-41635-qd3mkp`. The maintained fixture includes the boundary, future skew, missing publication, oversized body and invalid shape.

A stale or removed report gives Cargo no current Warden sample. The existing compiler-volume observation still participates in placement. The Warden may select the least-free volume among CAS, workspace and machine state, so remeasuring only the compiler disk cannot recover the selected host constraint. A complete physical fallback must remeasure the authoritative roots and their budgets. [Warden volume audit](warden-disk-volume-boundary.md)

The proof compiles the live Cargo observation and canonical reading functions with fixture clock and Warden directory inputs. It does not link or activate a new Repo binary. Native Windows and Linux execution and real Warden loss during a compiler run remain open.

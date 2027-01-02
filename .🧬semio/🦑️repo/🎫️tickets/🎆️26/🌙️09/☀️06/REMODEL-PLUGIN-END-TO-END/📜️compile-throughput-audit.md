# Compile throughput audit

In run 436, the first reported 2481 MB growth request combined the 256 MB compiler estimate with approximately 2225 MB of sampled non-compiler driver memory. The next 1559 MB request combined the same compiler estimate with about 1303 MB driver memory. The capacity ledger recorded real contention, including the 2457 MB floor, light-lane reserve and ahead reservations. Later growth for quote was admitted after 5 seconds and for syn immediately.

The TypeScript admission broker computes overhead growth as compiler estimate plus `nonCompiler()`. Its overhead cooldown only reuses a timeout for a same-or-larger extra request at the same allowance. A shrinking driver causes successively smaller requests to wait again, although the non-final serial fallback is available. The local room check also does not include ahead reservations or warden pressure. Current source declares a 30-second overhead wait; this live snapshot reported one minute. Supplementary growth is released with the unit. Governing routes are normal host-capacity and fleet scheduling; no build was started or modified for this audit.

## Overhead cooldown repair

The schema and TypeScript admission broker now reuse a same-grant overhead timeout for a smaller non-final unit only when a current host sample shows less room than the smaller request needs. A recovered or unknown sample retries the gate, and strict final links retain their prior handling. The language-neutral fixture is checked independently by SQLite and exercises constrained, recovered and unknown room. A broker-level regression simulates a shrinking driver, verifies the second constrained unit skips growth, and verifies a fresh ask once room returns. The focused run passed 4 tests and 39 assertions. The broader two-file run passed 11 tests; its unrelated Python oracle could not run because the locked Python environment is not provisioned. The canonical build was not touched.

## Locked Python environment follow-up

The sole broader-suite failure occurs before the Python oracle executes: `requireTestToolV1("python")` found no provisioned, lock-validated interpreter. The repository workspace environment exists, but its `bin/python` is a dangling symlink to the missing managed CPython 3.14.4 toolchain. The targeted managed command `repo tools setup toolchains python --language=en` entered the host capacity queue requesting 1024 MB, behind other work. It was cancelled while waiting to avoid adding contention to build 436; no install or unmanaged interpreter was used. Full rerun remains blocked until managed setup completes under available capacity.

## Inherited reservation for run 450

`repo capacity run --memory=<MB> -- <same repo browser-site command>` obtains one governed exact reservation before a new invocation. The host gate passes a live grant and plan to nested repo commands; the compiler reads that live reservation, and nested leases are not charged twice against the top-level ledger. Supplementary growth remains governed when the workload exceeds the exact booking. The observed decoder need was 3839 MB including 1777 MB of driver overhead, not a guarantee of later peak; the full-size booking can wait longer and remain reserved while the browser process runs. It cannot change a running 450. Prefer the route after repeated admission failures and when capacity can carry it.

The observed decoder top-up was admitted after 28 seconds and compilation began. The room-aware overhead cooldown remains in current source; inclusion in the running snapshot was not established, and the change does not exempt strict links or genuinely oversized units from governed admission.

## Run 462 remaining units

The active Remodel model request forecasts 2175 MB against a 768 MB grant and asks for 1407 MB of genuine unit growth; the gate reported 959 MB spare and 448 MB short. This is not an overhead-only request, so the overhead cooldown does not apply. The existing governor has narrow tolerance, fleet/host alone and timed-out non-final serial cases, but no demonstrated immediate fit for these facts. It can admit the queued growth when capacity becomes available, subject to its enclosing deadline. No alternative was found that preserves both the exact optimized component and the already-held lane without another reservation or a change to the work. No build was started or modified.

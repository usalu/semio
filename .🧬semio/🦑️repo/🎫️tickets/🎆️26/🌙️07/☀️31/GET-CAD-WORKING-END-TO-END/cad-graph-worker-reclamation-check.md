# CAD graph worker reclamation check

Dev CAD 50270 was live and waiting on previous graph generation 90355, whose service descriptor advertised two busy reads. Current generation 32400 and former generation 90355 were both live in an OS sample. Previously observed slice worker PIDs 71281 and 46647 were absent, which alone cannot establish that either generation is stale. The active authenticated Hub log reported a pool slot waiting for the host warden. No service generation was stopped.

The focused watchdog and generation handover suite exposed a test-harness issue. The run-alone watchdog case used a fake broker that always refuses growth, but also inherited the real 120-second grow-denial cooldown. Its assertion waited five seconds for entry to run-alone. The corrected harness explicitly disables growth for that scenario, exercising the existing path from a broker that cannot grow through run-alone worker death, replacement and the release of the waiting load. Production graph policy is unchanged. All 11 watchdog and handover tests passed after correction. The two adjacent tests for growth patience and re-admission passed with their own policies. This verifies the paths under test and cannot diagnose a live service handover or establish a browser result.

The strict native Stdio owner moved beyond its scheduler start into active build entry and source inventory. The Dev CAD launcher is still live without HTTP on port 6020.


## Dev CAD warden custody

The capacity status bound the operating-system stopped state of Dev CAD PID 50270 to the enforcing warden. It recorded subject `50270.2c0f1870`, process start 21:20:17 CET, and a guard suspension at 1796329590854 under warning memory pressure. At the later calm sample the launcher remained on the suspended list while the warden had resumed other exact PIDs, including Stdio's 16922 and a Bun eval subject, one at a time. The ordinary warden policy orders eligible resumes and waits for the previous one to settle. This changes the immediate Dev CAD diagnosis from a silent graph read to a confirmed host-managed pause within that read. No manual continue signal or duplicate Dev CAD launch was sent.

The graph-free authenticated Hub acceptance ingress is under preparation using the declarative test-file suite table. Its normal authority, finite phase, release configuration, and actual test execution must be verified before it can replace the still-live graph-backed request.


## Graph descriptor and compiler-image ownership

The warden explicitly resumed Dev CAD PID 50270, which resumed logging its wait for previous generation 90355. A direct read of first-party runtime descriptors established that PID 90355 still advertised two busy reads under the default state identity, and PID 58851 advertised one under that same identity. PID 32400 was live but belonged to the separate explicit repository-cache state identity and advertised zero busy reads. Its idle descriptor does not imply the predecessor of Dev CAD was idle. The prior default-state service log showed a real graph capacity wait. Port 6020 still refused the HTTP probe.

Strict Stdio reached the compiler image headroom gate. The exact broker 60934 was waiting for 15,139,602,432 bytes with a separate writer and prepared collector, so I stopped my additional unadmitted read-only reclaim preview and left the image's existing single-flight collector untouched. No cache content was deleted. [Stdio image ownership](cad-strict-stdio-image-ownership.md)


## Direct status of the waiting graph generations

I queried the declared graph status client directly against the known implementation and state identity for each existing runtime descriptor. This path connects to an existing endpoint and does not start a build or a new resident. It returned live replies from default-state predecessor 90355 (two in-flight, zero higher-level queued plans, one computed plan, no worker in the memory census), default-state successor 58851 (one in-flight, zero queued, zero computed, no worker in that census), and the unrelated explicit-state resident 32400. A busy read can occupy its slot while it waits on capacity and before a worker appears. The sample rules out an unresponsive predecessor and does not prove that the queued work is permanently stalled. Dev CAD is still waiting on predecessor 90355 without HTTP on port 6020. Neither service was stopped or replaced.

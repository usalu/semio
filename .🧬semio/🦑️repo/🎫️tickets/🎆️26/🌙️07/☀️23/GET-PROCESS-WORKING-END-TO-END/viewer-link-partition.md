# Viewer Link Partition

The production Viewer already exports `Process3dViewer` and `create_process3d_viewer`. The 200- and 660-step mounted archive laws use those exports and public framework test support. They now compile as the `mounted-copy-archive` integration target; 19 laws remain in the private unit target. The shared refusal assertion resides in a test-only source file included by both targets, with no runtime API change. Fixture values, production policy, archive exports, and witness diagnostics were preserved.

The native controller invokes Cargo once with `--lib --test mounted-copy-archive`, requires all 21 named laws exactly once and successful 19- and 2-test suites, requires all four nonempty archive/JSON files, and runs the existing archive preflight before writing a successful terminal receipt. A completed source check requires both suite receipts and archive pairs. This deliberately does not treat the prior one-suite run as proof of the new partition.

Validation: the lightweight controller suite passed all 9 tests, including missing/duplicate suite receipts, exact law multiplicity, and incomplete or empty archive pairs. No native build was started while the existing Viewer job remains queued; Rust compilation and execution remain unverified.

The earlier unpartitioned Viewer controller recorded exit 137 after its managed command received SIGKILL. It never produced a new archive law result. The terminal receipt binds that attempt to source 9186bd9aab50. The new partitioned controller viewer-archive-partition-d1204 owns a fresh process and will capture one source for both test targets. Viewer and Chromium browser verification now follow that new archive prerequisite. The retained material and Firefox controllers are unchanged.

The new runner captured source 17c6ec2a0cf0 and invoked Cargo with both --lib and --test mounted-copy-archive. A byte comparison found the held manifest and integration target match the current authored files. The held target contains the real INTERACTIVE_COMPONENT and both fixture sizes. Admission and Rust execution are still pending.

# Pane Cargo and actor generator custody

The source-bound pane Cargo run still owns `cad_editor_view_model` with both exact pane address tests. The sampled log contains 850 Cargo artifact rows, including 501 non-fresh rows, and no compiler-error record or test assertion. An OS process-tree sample showed its live Cargo child, broker, scheduler wrapper, and a running Rust compiler.

The writer-queue messages identified PID 28298. Its actual command is the actor type generation prerequisite of the live CAD TypeScript check. Repo's scheduler lists running job `2ab7eb1f-cf4a-44dc-875e-92793f3e50ce` for that same actor target, with no scheduler jobs queued in the sample. The earlier typegen implementation exited 75. Its owning output explicitly entered the current implementation retry and transferred the same 2,384 MiB reservation without requeueing. The later writer and its generator children were stopped in the OS sample. An exact warden alarm records guard suspension of writer PID 28298. This is live custody across multiple scheduler layers. Killing or rerunning the writer would discard a current prerequisite of the CAD typecheck.

Dev and authenticated Hub still own live requests and their pauses were also recorded by the warden. The Windows overlay preview remains requested under `39f3716ee37b` and the official status reports unknown operation ownership. The latest Dev HTTP probe still received connection refused.

At 10:07 UTC the pane log recorded warden SIGKILL of nested Bun PID 40428 with alarm `40428.0ab97a51@1796378810739`, danger trigger `compressed`. The outer pane watcher 57800 and its repository and Cargo orchestration PIDs 8240 and 16669 remained live on the subsequent OS sample. This child alarm is not the final result of the pane gate.

## Owned pane recovery

The core test process, Cargo and compiler descendants were gone after the warden killed nested PID 40428. Two later process-tree checks found only the exact frozen orchestrator's private reaper. The parent OS sample spent most of its main-thread observations in `kevent64`. The lane emitted heartbeats for more than two minutes without another compiler artifact or test assertion. The original process itself had no matching live capacity or lease row in the sampled status.

A unique successor watcher PID 54318, session 45913, was armed to wait for the original pane owner 57800 and the already-declared Stdio and component owners. After checking identities and the remaining reaper again, I sent SIGTERM only to the stalled frozen orchestrator PID 16669. It and its private reaper left. The original outer Repo wrapper published its normal root binding and the watcher wrote its authoritative receipt on `sha256:be0c4c49c2cd05fc05e6d67d851d49b2f637cbcf97740c09a0a514f9378d4db5`, exit 143, with no test pass. The original log recorded broader live-tree drift. The fresh successor will capture a new source cut after the current Stdio and component owners have room to run.

Dev resumed its graph and reached 137,856 distinct observations and 46 completed owner checks. Port 6020 reported ECONNREFUSED.

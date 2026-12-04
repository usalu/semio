# V11 signed native source requests

The managed 1,280 MB planning job is queued to derive Viewer and Mesh selected-source identities from the existing V11 lease, without capturing a new workspace. The exact root digest is `sha256:9ebbc867698ea213af42c66b38fded07328ce57b11cd14dc07705cca4c45293b`. The source owner PID 24576 and scheduler process PID 97746 are live. The issuer validates the held root receipt and owner before and after each selection and writes a new request only after measuring both selected identities.

The V9 Linux and Windows watchers still wait for workspace-ready workers and retain their original source contracts. A signed native request contains the expected selected-source digest, OS and architecture. The worker snapshots and tests its own checkout and signs the result and nonce against its registered identity. The request does not transport the V11 snapshot. Readiness therefore does not imply a matching selected source. An authenticated successful result must match the measured V11 digest for its selected suite.

Linux's recovery collector last reported 77,307 free inodes against 458,446 required despite ample free bytes. Windows had a fresh store-write wedge record and the launcher was already recovering the supervisor. No exact alternate ready worker was observed. No V11 remote test request has been submitted.

The focused native platform controller test passed both dispatch paths and matched seven behavior vectors and seven held-source verdict vectors against SQLite. It verifies the local controller logic and does not stand in for a platform execution.


The V11 planning command exited zero. Viewer and Mesh both selected 44,037 files with digest `d61afd048791ad0919fb31cd566daad8e85020ace41222f4f24ef39c0dc300a3`. Both selections differ from V9, which selected 43,990 files under digest `c3ac3f7075eb316cdb88d434e8a35b355092f94d92f70a24b0442ad7130a30f2`. The production request parser accepted the V11 identity for Linux x64 and Windows x64.

The V11 watchers are live under Linux PID 13426 and Windows PID 13422. I stopped both previous V9 watcher processes only after verifying that the new ones were running, no worker was workspace-ready, and neither old watcher had a worker child or an attempt log. At the latest check both V11 watchers were still waiting for a workspace-ready worker.


A live worker-status query returned exit code zero with 18 worker rows and a separate diagnostic saying the section was incomplete because its reader timed out. The readiness watcher now reports that diagnostic when its requested platform has no eligible row. It continues to wait in that case, and still checks exact source and signed results before accepting any execution. A focused regression covers a partial response, a complete response with no ready worker, and the next ready response. The existing V11 watchers were left running.

### Linux workspace inode recovery

The latest complete worker record places g1-m04 at tools 4/5 and reports 109.9 GB free. Workspace admission depends on available inodes in the worker's dependency cache filesystem. The readiness owner already runs the bounded dependency cache collector under its generation lease. The retained dry-run found no reclaimable generations, and a competing request was refused while the owner was busy. The signed V11 watcher remains live and dispatches once the worker reaches the workspace stage.

An isolated 18-row worker status sample still showed g1-m04 at Linux `ready`, tools 4/5, and g1-m05 at Windows `silent`, dependencies 3/5. Its worker reader reported an incomplete section after a five-second timeout. The watcher requires `ready` and the final `workspace` stage for the requested OS. Both owner processes remained live and no new signed execution was verified.

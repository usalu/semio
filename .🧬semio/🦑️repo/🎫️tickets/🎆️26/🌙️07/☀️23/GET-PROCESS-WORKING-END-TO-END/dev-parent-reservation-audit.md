# Dev Parent Reservation Audit

The captured observation at 1796339111880 shows PID 9244 admitted at 1796332292165, 6,819,715 ms earlier, with 768 MB reserved, 0 MB observed, no retainReservation and no resumedAtMs. The authored default ramp is 60,000 ms. Admission therefore books and commits 0 MB for this grant: the non-retained grant is past its ramp and its observed amount is zero. Its CPU remains counted. A later status at 1796339164775 reports the same parent and a 512 MB idle charge, although that was the idle policy result rather than the admission charge.

The parent lender requires a recorded wait episode and either no live child or a tree in which every descendant is marked waiting. Independently admitted active or unmarked descendants prevent a whole-tree wait. The graph-plan observation excludes attached graph-plan descendants, whereas the waiting-tree test still examines descendants. The absence of lending has not been traced to a specific unmarked live descendant; do not infer a live owner is safe to manipulate from this observation. Even a supported marker-based handover cannot release the apparent 768 MB from admission, because it is already unbooked. The captured 2,028 MB spare remains below the 2,560 MB request.

The status and doctor idle reports now use the same committed-memory calculation as admission in TypeScript and Rust. This changes presentation only, preserving the existing admission and lending decisions. The shared report fixture covers settled non-retained, retained and ramping grants, with actual budget differences of 0, 540 and 512 MB respectively. The retained 284 MB observation is charged 540 MB (284 plus the 256 MB retained margin), not the raw idle-policy figure of 568 MB. Both implementations compare the report with a full admission evaluation. The entire focused TypeScript file passed: 6 tests, 83 assertions. The Rust owner is `semio-framework-repo-cli`; its focused managed Cargo test passed the edit-health wait and captured a consistent source snapshot but is queued for capacity behind existing requests; no Rust result is available yet. No live owner was changed.

### Canonical Process3D launch priority

The scheduler accepted a top-priority mark for the existing canonical dev job (3f6c79c0-0258-4dbd-828e-d97456c052fd). A fresh structured query reported `top: true`, position 1 and the original 1536 MB reservation. Position was 11 before the change. The scheduler does not preempt running work. The same launcher PID remained alive after the change and had no TCP listener at sampling.

### Memory gate priority propagation

The structured host capacity report showed the same launcher PID 36894 waiting under request hoBjm1UDIbnrwIrD5MmpeA. The request inherited scheduler job 3f6c79c0-0258-4dbd-828e-d97456c052fd and already carried top priority and the retained 1536 MB reservation. Scheduler admission and host memory admission are distinct. At the sample, the gate identified the managed budget as the binding limit and reported 477 MB reachable. A second priority request would leave the memory limit unchanged.

### Host footprint and source-holder custody

Near the active dev wait, the warden charged 13,365 MB across 474 processes outside its grant/subject roots. The process tree report attributed 7,602 MB to the desktop process tree and 1,266 MB to fleet bootstrap. The per-process measurement uses macOS physical footprint where available and RSS as fallback. It can include compressed memory and is unsuitable for direct comparison with the host residual alone. The code counts each eligible process once before grouping the tree summary, and the sample does not establish duplicate process attribution. The idle 512 MB booking flagged in the report belongs to the live V10 sealed-source holder PID 93421, observed at 58 MB. That holder is still required by the active candidate. The process census did not establish a stale task-owned consumer that can be stopped.

### Dev accepted by the host and then suspended

The same 1536 MB capacity request was granted. Launcher PID 36894 spawned the canonical root dev command as PID 97667, which reached the Darwin descriptor-emitter stage. Warden then suspended the grant and its process tree for memory pressure. At the observed sample it reported danger with a compression trigger, 946 MB observed on the retained grant and no TCP listener. The launcher and child remain live. Waiting for the Warden to resume preserves the current admitted run.

### Descriptor compiler growth inherits launch priority

The resumed launcher entered a live descriptor Cargo build. A compiler unit then requested a 2560 MB growth grant. The gate identified it as request eRmLzCgW_rpgfcc8zwoSqA, owned by PID 97667, linked to the retained 1536 MB parent reservation and inheriting the existing top-priority scheduler ticket. The admission decision was wait for memory, with 1809 MB reachable and budget binding. Increasing priority again cannot grow that budget. The prior 1536 MB change took effect through boot and its child priority dependency.

### Descriptor growth deadline and live retry

The descriptor wrapper reported that `semio_plugin_describe` needed about 4096 MB total and expired its first 15-minute growth attempt. The original dev and Cargo processes remained live and submitted the replacement growth request Wt9KPYQ_dRa7dKomQV2WAg. The growth request is for 2560 MB in addition to the retained 1536 MB parent reservation. The same dev process holds the prototype Cargo custody and target recipe leases. The process census found no separate matching descriptor emitter build. This deadline was a growth attempt failure and did not terminate dev.

### Terminal descriptor failure and larger retained retry

The 1536 MB launcher exited after the descriptor wrapper reached its overall parent memory wait limit. The wrapper reported 2770 seconds in the parent wait and a required total of about 4096 MB. The old launcher, dev child, Cargo process, and compiler wrapper were absent from the process table before starting a single canonical retry with a retained 4096 MB reservation. New launcher PID 93136. No new listener had been established at this check.

### Dev scheduler priority and material backfill

The restarted dev scheduler job entered host admission with a 4096 MB top-marked request. The earlier Concrete request of 2560 MB showed queue-order while dev itself showed memory. The live gate could not admit either at the sample. Cleared dev’s absolute top override and left the outer scheduler class interactive so the main acceptance pipeline can use a smaller eligible slot as memory recovers. The existing physical dev request returns to its original batch priority. Both jobs remain live under their original reservations.

The canonical dev launcher is still alive under PID 93136 and waiting for 4,096 MB. It has not spawned the dev command or opened a listener. The earlier acceptance preview stopped with V10's Firefox group. At the current audit port 6022 was unbound, and the repository service on port 6090 was not serving a verified Process preview. The previously published V10 bundle is intact. Running a second preview would need another admitted reservation and a port separate from V11's Firefox preview.

### Source-cut Process dev launch

The ordinary dev entry point can build and publish components into the live profile's shared paths during startup and activation retry. The acceptance owners are still verifying those paths. The old launcher PID 93136 was still unadmitted and had no child when it was stopped. Its replacement PID 93696 uses `repo capacity run --memory=4096 -- repo ./📜️script.ts dev playground process3d react prototype --source-cut` so component publication, activation, and serve state are scoped to the prepared source digest. It must prepare and build its selected boot closure before serving. The replacement had no child or verified listener at the immediate check.

### Preview prerequisites for the held V11 candidate

The managed source-cut launcher PID 93696 is live and has no TCP listener. The ticket preview uses the shared prototype activation paths. Its activation helper verifies every entry in the five-component acceptance manifest before staging extensions or writing the activation receipt. The source-cut dev entry point also requires a committed activation. V11 has dependency proofs for Process, Robotic, and Wood. The [material reuse check](v11-material-reuse-check-2026-12-04.md) confirms the earlier Concrete and Metal bytes each have three different source dependencies. The shared preview would serve the prior publication if started before V11 activation. The poll at 19:21 CET returned connection refused on 6022.

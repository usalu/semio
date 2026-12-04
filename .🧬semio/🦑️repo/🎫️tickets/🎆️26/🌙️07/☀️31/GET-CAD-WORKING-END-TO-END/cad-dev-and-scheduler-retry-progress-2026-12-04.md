# Dev CAD and shared build progress, December 4

## Dev CAD

The normal Dev CAD target, `repo run @semio-tech/framework-os-dev:dev-cad-react-prototype --lang=en`, remains active under wrapper 50156 and launcher 52362. Its resident graph worker resumed and reached 9,905 observations in its current attempt, with 96 owner checks complete and 59 restored checkpoints. The previous worker was ended under host pressure at 3,647 MiB against a 4,005 MiB reservation. The replacement requested 2,658 MiB. The passive HTTP probe saw connection refused on port 6020, and the launcher has yet to emit the serving marker. Startup still requires the graph and its declared artifacts. There is no verified HTTP completion time.

## Current acceptance evidence

- Native OBJ, BREP, Sew, and overflow-safe STL sniff have source-bound passing receipts. The normal Repo OBJ test also passed all three named assertions on its captured sources.
- The released Actor binding generator completed as an actual dependency of the authenticated Hub command. That command has yet to reach Vitest. Its first Nx attempt stopped in Framework Rust binding generation, which now selects the exact library export law. The older Hub continues to wait on the current Dev graph generation before deciding on a retry.
- The Component producer passed `repo preflight` and entered `cargo:build-entry`. The host warden ended its child with SIGKILL under compressed-memory danger, alarm `63328.9a2da99f@1796385243112`. Producer exit 137, snapshot `sha256:7a793be9578a`, and the reported source drift rule out a current Component pass. Recovery owner 80246 is armed and will wait for Hub 75291 to retire, sufficient physical backing, a clear enforcing warden, exclusive producer ownership, and a fresh source-bound preflight.
- The latest exact child History receipt is also exit 137, after alarm `52992.4e563aad@1796384967041`. Its standard four-law successor remains queued behind the standard paid test. Menu Puzzle timed out with exit 124 and no matched law. Jack and Flow have separate owners. These results remain pending.
- The authenticated Hub, current TypeScript typecheck, browser, package and private acceptance, native editor and Stdio gates, and Linux and Windows browser checks are still open. No trustworthy finish time is available while graph reads and native builds can be paused or cancelled under host pressure.

## Repo scheduler correction

The retry loop used to request another graph plan even after all retry attempts were spent. The terminal branch now returns the original outcome before any extra graph read. The focused production test first observed three graph reads for a two-retry budget, then passed with two. Three focused Bun tests passed with 24 assertions. SQLite independently agreed on all four fixture cases. The running Dev and Hub processes were left in place. The change applies to subsequent invocations, and the current Hub is still eligible for a real retry.

## Long-term development speed

1. Give any invocation that returns from execution to graph planning a bounded planning reservation. Require fair readmission to execution and republish the granted width before a tool starts. The sampled Hub row still advertised 3,251 MiB during graph waiting with 142 MiB observed. The live gate showed that the row was outside its ramp and carried no retention flag. The published reservation therefore does not account for 3,251 MiB of current admission pressure. A separate bounded planning phase can still clarify accounting and prevent upcoming work from holding an execution ramp during a graph wait.
2. Keep the resident graph warm across queued commands and persist checkpoints at an independently observable boundary. Expose active CPU, capacity waiting, and predecessor custody as separate states, with a specific owner and recoverable checkpoint. That would make productive graph work and resource starvation distinguishable immediately.
3. Build and promote each Component, binding, and frontend input once by source digest. Let Dev startup, authenticated browser smoke, and platform checks consume the same verified artifacts. Admit one memory-heavy local producer at a time under pressure and use fleet capacity for independently schedulable units. The successful standard OBJ run used 41 offloaded compilations, and the retired Stdio attempt used 300.
4. Put the Linux and Windows real-browser gates on workers whose tool refresh, inode headroom, and content-store write admission are verified continuously. Request a runner only after those prerequisites are visible. The observed Linux CAS refusal and Windows stale tooling make standalone worker readiness insufficient.

The 16 GiB local machine is constrained by memory pressure and swap, so increasing local concurrency has repeatedly cancelled work. The native fallback is active while the requested Terra worker slots are quota-limited. Host protection remained enabled.

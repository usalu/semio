# Host Capacity Head-of-Line Wait

At 12:20:41 UTC on 2026-12-03, the host had 10 cores, load 4.56, normal memory pressure and zero swap traffic. The admission decision showed 3,009 MB current memory headroom, 7,232 MB reachable after draining, and zero unrealized reservations. The oldest request, a fixed 4,096 MB typecheck compiler, had waited 1,142 seconds and received `memory`. The 2,048 MB public C++ verification had waited 667 seconds and received `queue-order`.

The recorded host, grants and waiter rows reproduced all eight decisions through the same admission evaluator. With the waiting C++ request alone and the live grants intact, the evaluator admits its full reservation. In the counterfactual where all live grants finish, it admits the oldest typecheck first and still keeps the C++ request behind the next waiters. The live sample's calculated backfill window was 30 seconds. Policy protects the next reservation after the head-of-line threshold of 60 seconds. A batch request admitted only by removing the other waiters is evidence of this queue rule, while the actual 4,096 MB compiler still requires additional memory to run.

| Run | Last recorded wait before outcome or inspection | Observation |
| --- | ---: | --- |
| Retained C++ pair | 305 s | Admitted. At 17 s, 2,442 MB was available to a 2,048 MB request and the decision still cited queue order. |
| Native C++ pair | 943 s | Still queued. Five logged samples had 3,105–3,626 MB available and the decision cited queue order. |
| Native typecheck local and placement suite | 160 s | Admitted and passed. |
| Public paired typecheck | 367 s | Admitted and ran both checks in 1.996 s. |

## Active Graph Owner

The physical resident descriptor for socket tag `04e06b201fe1` identifies PID 64587, process start `1796292926000`, and instance `570a8a974c6526b9`. Capacity ledger grant `eDJv7Pz-DaHC9bq7kJDnsQ` belongs to that resident. It had a 1,536 MB reservation and 4,343 MB observed footprint in the follow-up sample. The warden attributed 4,332 MB of that footprint to the resident's direct slice worker PID 14474. The earlier typecheck request belongs to PID 5687, a worktree supervisor whose parent is PID 803, in a different process group and ancestry. Its own 3,600 MB edit-health grant was lent and excluded from the active charge.

The 12:23:49 UTC slice sidecar was written by PID 14474 at 1,321 seconds of uptime. It reported pass 3, 619 of 624 projects, and a 3,862 MB process footprint. The exact owner log advanced from 618 to 619 projects and showed Rust inference for `@semio-tech/framework-schema` followed by command-source package work. The worker also used 98.8% CPU in a process sample. The record establishes active graph work with a separate waiting typecheck process tree.

After the `framework-schema` notice at 619 projects and 99 rows, the owner logged six `build:command-source-packages` checkpoints and one `build:closure-graph` checkpoint before the next Rust project started. In `script-inputs`, `closurePackagesV1` visits each physical file in a command, tool or provider closure, observes its module analysis and resolves its external imports. The package-set callers reread and hash the 605,446-byte Bun lock and its patch inputs to reuse the existing lock graph. `sharedGroupV1` also uses the same progress label when it revalidates or replays recorded observations. These notices identify an area of work. Their count cannot distinguish analyses from validated cache deliveries.

At 12:25 UTC the worker had completed all 624 projects, then entered the second physical inventory verification attempt. Its sidecar reported 34,341 distinct source observations and 27,520 verified memo rows. The earlier sidecar also recorded a 215.3-second collection and roughly 7.75 million strings and 3.06 million objects after the collection. A change to package resolution would need to reuse the admitted lock revision and carry the source observations for every consuming closure.

After the live graph grant cleared, a 4,096 MB reservation was admitted ahead at 1,058 seconds of C++ wait. The Linux guest's 3,584 MB request and two cache collection requests then entered. At 1,082 seconds the C++ request had no waiters ahead, and only 99 MB of headroom remained. The reason changed from queue order to actual memory availability.

The admission policy and running jobs were left untouched. The captured status, owner, progress and replay evidence remain in the ticket's generated area during verification.

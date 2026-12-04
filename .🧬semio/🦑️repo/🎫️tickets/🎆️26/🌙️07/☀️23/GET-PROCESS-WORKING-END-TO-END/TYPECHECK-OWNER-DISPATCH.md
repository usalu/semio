# Typecheck Owner Dispatch

Generated-input production passed `--repo` before `run`, selecting the native Compose CLI instead of the build API. The producer now uses the portable workspace environment through `bootstrapRepoCommandV1`, while stripping snapshot variables.

The focused producer test failed before the change and passed afterward (one test, seven assertions). It covers command arguments, workspace environment, snapshot sanitation, failures, cancellation, and successful owner callbacks.

Other uses of `publicRepoCommandV1` include `run` calls in routing, incremental benchmarks, and disk recovery; these warrant separate review because the same CLI-selection issue may affect them. No full typecheck was started.

The reachable `schema runtime-graph` contribution had the same launcher issue. Its dispatch now binds the workspace through the bootstrap launcher and forwards that environment to the owned command. A focused route test passes (one test, four assertions). An initial variant using full discovery timed out and was terminated by the memory warden; the focused test uses the route independently asserted by the existing discovery test.

Disk recovery image regrow/reclaim targets and the disk watermark and ledger `cache gc` children also selected the native CLI through `--repo`. They now use the build launcher and retain clean environments and recovery markers. Focused image target regression passed with 14 assertions; the existing watermark child-process regression failed before the change and passed afterward with six assertions, including cancellation.

The incremental benchmark acceptance, planning, and fleet live build paths also sent `run` behind `--repo`. Each now uses the build launcher and binds the workspace in the child environment. Focused acceptance, planning, and fleet tests passed with 10, 2, and 4 assertions respectively; the first two failed before the fix. The shared incremental runner now routes `run` and `graph` through the build launcher and binds the disposable workspace in each child; native verbs retain their original route. No benchmark was launched.

Shared incremental launch tests passed: two focused tests with five assertions covering build/native classification and child environment, plus the existing language-agnostic fixture and Python oracle test with eleven assertions.

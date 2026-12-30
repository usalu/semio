# ac retained admission and completed-child evidence — 29 December 19:04 UTC

## Route and limits of proof

In current checked-in native source, the ordinary `repo tools exec cargo -- update --workspace ...` command is classified as `tool-query:script`: `🧰️tool-registry/⌨️command/🚦️admission/🦀️.rs:177-189` calls `cargo::lock_resolution`, whose authored `lockCommands` include `update` (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧬️schema/🔣️.json:10`). The current policy's nominal fixed tool query is 512 MB (`🏗️build/🔣️policy.json:448-452`). The native tools exec owner resolves this classification at `⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs:90-98` and calls the admission at `:231-248`. `stageCargoEnvironmentV1` and `stageCargoOwnRunV1` preserve the inherited capacity environment while removing only stage run-record IDs (`🎭️stage-run/🦀️cargo/🟦️.ts:46-54,129-138`); the registry allows `SEMIO_*` and Bun/Cargo use inherited environments (`🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json`).

Given a recognized live physical ancestor grant and unchanged policy, `🌡️host-capacity/⌨️command/🏃️run/🦀️.rs:172-207,229-258` selects inherited admission; `📏️decision/🧭️run/🦀️.rs:95-100` gives a tool a policy reservation, and `🎫️gate/🚪️selection/inheritance.rs:48-70` opens a fenced `BorrowedAdmission` for eligible non-retaining policy requests. The tool request's standard constructor sets `retain_reservation:false` (`📏️decision/🧭️run/policy.rs:145-153`). Thus source supports the intended nesting when that actual ancestor grant is held and recognized. This is not a guarantee of available memory or of that source being identical to every previously installed binary.

Actual installed nested smoke `20261229T151204007Z-90002-ajt9q3` reported startup admission 512 MB, retained parent 768 MB, then a `repo tools exec cargo -- locate-project` child exiting 0. `locate-project` is also an authored tool-query rule, but the smoke is an earlier different command and binary context; it does not prove that the stopped ac `update` ran under 1,280 MB. The standby `20261229T183842376Z-2866-mh7v30` exited 130 while still waiting for its initial 512 MB startup request; it never demonstrated the desired retained 1,280 MB grant or child inheritance. Once a future owned attempt has actually acquired that parent, use its own maintained grant/ancestor evidence and child admission record to confirm the installed route; do not infer it from the nominal command or from the unconditional `[tools] cargo waits for machine capacity` notice, which is printed before admission whether inherited or fresh.

## Exact stopped ac children

The cancelled parent `20261229T181319442Z-52206-isp5hx` reached 4 of 254 and exited 130. The first three named child run records report successful online updates against the held pool manifest:

| Child run | Workspace | Exit | Run-record duration, including wait |
| --- | --- | --- | --- |
| `20261229T181554005Z-57452-f8utx3` | `✏️s` | 0 | 654,252 ms |
| `20261229T182650062Z-78517-gti7d3` | Writer bridge | 0 | 619,842 ms |
| `20261229T183710221Z-99942-7t2ot9` | Writer artifact | 0 | 14,666 ms |

Point-in-time queue records bind the first two exact child PIDs to separate fixed 512 MB requests: `20261229T181638582Z-58895-606g3b` and `20261229T182808030Z-81263-kz059a`. These are **waiting** observations, not peak resident measurements. The child run records contain no RSS/peak value, and a bounded search of contemporaneous local run logs found no PID-bound peak record for any of the three. Their successful status does not establish a safe peak or that 1,280 MB covers the entire wrapper plus Cargo process tree. Durations include admission waiting and must not be presented as Cargo CPU/runtime measurements. No reservation, process, source, lock stage or Pages state was changed in this audit.

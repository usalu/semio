# MCP Serving Ownership

Root `📜️script.ts` receives the service port from `withRootCommandCapacityV1` but discards it. Workspace policy entrypoints create nested invocation capacity frames; the framework invocation frame currently stores only environment and initial readiness. The MCP staging owner has independently overlapping initial preparation, model builds, watcher restages and asynchronous child starts. `runMcpOs` ends with `process.exit`, bypassing normal root grant cleanup.

A safe implementation must propagate the actual service port across both invocation frames, serialize activity count and serve/rebuild transitions, and retain activity from before command/restage work until actual child spawn readiness or cancellation. Initial preparation, component admissions, model builds and restaging must all be counted. False serve must not be interpreted as a reduction; after a successful reduction a false or failed rebuild must prevent work. Shutdown closes admission and drains all work before normal process unwind. Existing nested capacity grants stay intact.

The gateway owner added asynchronous command and a post-spawn callback. Correlation between each command signal and its eventual spawn/settlement is still being coordinated; overlapping aborted starts cannot safely be matched by path or completion order. No partial grant transition was enabled.

## Staged implementation

The root service port is passed through workspace invocation frames. The MCP serving capacity owner counts accepted work before awaiting the serialized transition, waits for successful rebooking after serving and drains on close. Staging wraps preparation, model builds, watcher restages and asynchronous child starts; a start remains active until the gateway's protocol-ready callback, settlement or abort. `runMcpOs` now sets exit status and unwinds instead of exiting inside the root grant. The language-neutral serving ledger and SQLite oracle cover sequential and overlapping activity, and a focused test covers rebooking refusal and close drain. Existing source-extraction publication bindings were adjusted for asynchronous command.

The gateway protocol-ready hook is being implemented by the parent. Until it lands, the integrated contract cannot be verified or safely treated as complete. No heavy test or process control was run.

## Remaining activation blocker

The root service handoff remains disabled. Child settlement calls the temporary publication owner synchronously, whose drain can stat, rename, delete and write files. Shutdown discard has the same physical effects. Those effects must be admitted and joined under a bounded cleanup owner, with durable claim release preserved, before the service port can be connected. The staged controller and integration are not a completed or validated solution.

## Deferred retirement design

Temporary owner settlement now records claim release synchronously without deleting files. Discard marks the retained set for retirement without draining. Optional retirement is separately admitted under the activity owner; EOF aborts queued optional retirement and leaves the durable owner marker for the existing dead-owner sweep. The temporary owner is constructed lazily inside gated snapshot work, rather than sweeping at probe construction before initial capacity. The gateway now awaits asynchronous settlement. A focused regression checks that a released claim permits the later sweep. Root service handoff remains disabled pending focused integration validation.

## Activation and validation

After the parent verified eight gateway readiness/settlement scenarios, three controller scenarios and seven temporary-owner scenarios with direct Bun/SQLite, the root service port was connected. The controller vectors also matched the independent fixture in direct transpiled execution. Model subprocesses retain their own grants: the component builder strips inherited host grant variables before spawning its repo child. The initial preparation, model/companion work, publication restage and child startup remain counted until they settle; shutdown joins gateway settlement and leaves optional retirement for later when cancelled.

The full source-extraction publication suites and a live end-to-end root capacity session have not yet been verified. No managed heavy test was started in this task.

The focused publication suites subsequently passed 54 tests and 435 assertions after explicit mock admission was supplied and the missing warm model vector restored. The current controller suite passed three tests and 11 assertions; the temporary owner suite passed seven tests and 46 assertions. The parent reported the full gateway suite passed 76 tests. These are focused direct harness results; a live root capacity lifecycle remains unverified.

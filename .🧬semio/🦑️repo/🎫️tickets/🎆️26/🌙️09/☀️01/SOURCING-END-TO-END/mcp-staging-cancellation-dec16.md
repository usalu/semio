# MCP Staging Cancellation Boundary

At 17:51 UTC PID 19097 was the owner of the MCP stdio service and a separate 2,048 MB capacity command grant. Its direct children included live MCP server PID 19445 and Cargo PID 22202. Cargo had its own process group and five long-lived Bun wrapper children. The process listing alone does not establish a kernel stall or permission to interrupt the client.

Official scheduler status reported one running `mcp-native-preparation` job, one ticket, agent `codex-2f784dc3`, and a 512 MB scheduler compile reservation; this is separate accounting from the 2,048 MB capacity grant. `repo scheduler cancel <ticket>` is documented to stop that ticket's running command. The source routes the scheduler work's abort signal into the MCP staging build. The warm gateway's current source retains an already usable published server when staging fails; if no server is usable it fails the gateway. A running sibling server is not proof of the gateway's internal usable/handshake state, nor of which source version is loaded.

An official ticket cancellation is therefore a narrower supported boundary than stopping the stdio owner, but uninterrupted client service and complete descendant/grant settlement require live verification. This audit did not cancel, signal or change anything, and did not expose client or capability values.

A read-only scheduler checkpoint identified the live runner and ticket as `4907ec44-0ff8-43ba-ada8-7260e7f465fb~1`, including the suffix, with owner process 19097; the unsuffixed earlier ticket is historical. Checkpoint state is not a freshly locked status. Gateway and dev-owner source modification times predate the process birth, consistent with the currently read failure-retention logic but insufficient to prove loaded bytes. No independently attributable handshake or `usable` flag was found; no frame was sent into the client's stdio.

## Scoped cancellation and actual service outcome

Two separate wrappers in the exact Cargo group reproduced the Hub's Bun read/open signature after 84 and 64 minutes. The five staging children had no compiler children and each last recorded a manifest publication followed by a remote miss. Sampling ran as `20261216T175203302Z-548-fidskr`. The current scheduler confirmed this exact single-ticket group was still running after 5,923 seconds. The repository scheduler cancelled only ticket `4907ec44-0ff8-43ba-ada8-7260e7f465fb~1` at 18:59 Berlin via `20261216T175908380Z-6974-c8baj2`.

The repository capacity query subsequently showed the 2,048 MB staging grant had been released. The exact Cargo PID and all five wrapper PIDs were gone. Gateway PID 19097 and the already running MCP server PID 19445 remained alive with their original parents and process groups, and the 320 MB interactive service grant remained. The process recheck was `20261216T175938865Z-7254-6dyki1`. No client protocol frame or unrelated signal was sent. The local-only traced Hub owner also remained active.

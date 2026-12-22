# Generated stage queue age after a source restart

The WGPU replay logged a 6,850-second wait before its 1,792 MB generated-stage grant at lines 861–862 of `projection-wgpu.log`. A named import failed during a concurrent source edit. The outer command restarted at line 878 and its replacement waited from zero seconds at line 879.

`🧱️stages/🟦️.ts:55–74` validates the request, starts a new process and removes the private request/result directory when the attempt ends. The child at `🧱️stages/📜️script.ts:12–15` asks for its own generic root-command grant. `🏗️build/🌡️host-capacity/🟦️.ts:171–186` generates a new host request ID and supplies no queue-arrival witness. The exact host gate already accepts `queuedSinceMs` for repeated admissions by one caller and bounds it to three hours. The old wait was within that bound.

`🧷️format-stamps/🔄️reexec/🟨️.mjs` restarts the entire implementation through its supervisor and supports registered argv resumptions. The existing grant custody path would transfer an old grant. Preserving only queue age across this boundary needs a scoped, supervisor-bound stage receipt. It must carry the actual initial stage arrival, be associated with the same logical launch and exact workspace/stage/input, and be discarded when that stage succeeds, fails permanently, is cancelled, or changes its request. The replacement can then use that receipt to request a fresh grant while preserving fresh source validation.

There is no current stage-arrival receipt, private stage reentry argument, or existing cross-process field for this purpose. A free-form environment timestamp or generic stage label would allow unrelated stages or invocations to inherit the wait. No executable files changed. No live jobs or host reservations changed.

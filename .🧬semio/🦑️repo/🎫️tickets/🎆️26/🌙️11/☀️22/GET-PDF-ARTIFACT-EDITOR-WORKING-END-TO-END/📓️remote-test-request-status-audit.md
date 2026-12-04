# Remote Test Request Status Audit

The active requester logs show streamed compiler artifacts, but neither establishes a terminal test result. The snapshot stream subsequently reported waiting for a machine and running on another machine; the last named worker is therefore not conclusive evidence of current placement.

The supported `repo remote-execution status [--join <worker API URL>]` reports scheduler worker, queue, and counter information, but does not itself establish correlation to these requesters. The scheduler journal implementation at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/📓️journal/🟦️.ts` records unfinished action identity, stage, attempt, and worker. The retained requester logs did not expose the action identity needed to join a journal row safely. Aggregate fleet status is insufficient to identify either action or prove a stall.

The checkout-test client at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts:94` follows chunks by a private nonce and returns the worker origin, replica cut, structured result, and exit code on completion. Retain the live requesters and await their terminal result or an explicit error. No retry, cancellation, or cargo invocation was performed.

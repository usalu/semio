# Dashboard terminal input admission

A multitask dashboard can buffer terminal input faster than its daemon accepts it. The connection previously admitted each input frame separately. When the remaining queue fit only the first frame of a bracketed paste, its opening marker and some text could be delivered before the later frame failed. The task would miss the closing marker.

An input event now stages bounded frames under one outbound lock and commits them only when the complete batch fits. The existing byte limit and frame format still apply. The writer wakes once after the batch is queued. Empty input, ordinary control messages and the connection's close/Detach path keep their existing behavior.

The neutral fixture covers a partial fit, exact fit, a one-byte shortfall, available space after drain, encoding failure, one frame and empty input. The SQLite oracle matched all seven cases in `20261217T053329635Z-13506-5pq9gk`. The pre-edit source model reproduced three cases that left a queued prefix in `20261217T053354666Z-13900-hsyjh2`.

The [isolated Rust probe](dashboard-input-batch-proof.py) compiled the live queue, input admission and encoder from source through stdin under a 512 MiB Repo grant. Run `20261217T053543063Z-15386-i887aq` passed three tests. They cover the shared neutral vectors, a real multi-frame bracketed payload rejected and then retried with both markers intact, and ordinary controls plus a closing queue. The earlier isolated harness compile failed because its decoder dependency was absent. The final probe independently checked the wire frame bytes and did not need that decoder.

This proves local queue admission. A disconnect after enqueue can still interrupt transport, and admission does not acknowledge consumption by the child process. The isolated host harness uses transport doubles. The full dashboard crate and physical Linux, Windows and devcontainer execution remain unverified. No dashboard process ran.

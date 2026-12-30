# Flow capacity waiter

The 3,296 MB Cargo request `3d2b018c6aad66ec56793476e1fb38c5` belongs to live PID 21033, a prototype `semio-os-flow-preview` test of two exact payload cases. Its process ancestry leads through the repo test-rust door to PID 13116, itself a child of the Codex app-server (`20261227T041905532Z-55875-jbndmw`, `20261227T041917140Z-56271-9vgcbr`). Repository run `20261226T201414266Z-13116-9wl5xb` remains marked running; its output was updated at 04:19:23 UTC and continues reporting a capacity ledger wait (`20261227T041930837Z-56696-i4z7pr`, `20261227T041937067Z-57012-x6goic`). Long elapsed time does not establish abandonment.

At the same sample the descriptor's 3,328 MB growth request and the Flow request both had `queue-order` verdicts; this alone does not establish that one directly blocks the other. The idle grant list was empty. No process or reservation was changed.

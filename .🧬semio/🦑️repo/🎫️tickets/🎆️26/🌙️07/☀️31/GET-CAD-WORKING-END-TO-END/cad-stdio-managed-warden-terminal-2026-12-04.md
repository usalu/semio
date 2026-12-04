# Stdio managed-warden retry exhaustion

Stdio owner PID 16901 retired after Repo ran three native attempts against source snapshot sha256:59085c63d2a5. The final Cargo child PID 6767 received SIGTERM while holding 1,531 MiB of a 1,536 MiB reservation. Repo returned 1 once its two retries were exhausted. The raw output has no named registration verdict. The source verifier returned a failed receipt. Repo also reported that the build rewrote Hub’s Cargo.lock in the held lane and discarded that rewrite because the live lockfile changed concurrently.

The final Cargo tally records 446 units, with 101 local hits, 45 local compiles, and 300 unit compiles offloaded to other machines. Those counters describe the completed preparation and compile work. The native Stdio registration gate still needs an exact verdict.

The existing successor PID 14029 retired without creating a Cargo child. The retry verifier now recognizes the exact managed terminal only when the archived receipt, unique source capture, root terminal, final warden summary and matching Cargo cancellation agree. The check rejects duplicate captures or terminals, a mismatched process, and any named test result. The independent SQLite regression reproduced the refusal before the change. All 19 verifier tests passed after the change, and the real archived terminal authenticated its retired PID 16901.

A single successor, PID 96464, waits for the prior successor and the live original Hub and Component owners, then takes a new root snapshot through Repo after normal memory and physical storage admission. Component is already in its authoritative preflight. There is no Stdio replacement Cargo process yet.

The original Dev CAD process received a 3,545 MiB graph slice grant after the previous generation cleared, and then reported 105,397 source inventory observations. Port 6020 still refuses TCP. Neither authenticated Hub nor the managed browser has emitted an acceptance verdict.

# Capacity and Live Processes

At 19:22 UTC on 2026-12-20 the worker-status service and desktop client answered under their existing PIDs. The replica daemon PID 36025 was alive. The persisted readiness state remained on attempt 416 with a `native` standing; this does not prove a successful native setup.

The capacity gate showed several long-lived reservations. Process inspection identified active OS MCP development sessions and their Cargo builds, plus a playground stage; their existence is not evidence that they are stalled or expendable. They were left running. The low-memory read-only inspection was submitted with an explicit 128 MB capacity reservation rather than bypassing the gate. The replica status query remained live when observed.

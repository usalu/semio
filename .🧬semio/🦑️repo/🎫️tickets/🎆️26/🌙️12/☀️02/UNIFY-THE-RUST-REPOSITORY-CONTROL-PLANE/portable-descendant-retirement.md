# Portable descendant retirement check

The admitted-child regression now waits for the real grandchild to connect a loopback socket before requesting cancellation, preemption, or an exit-7 parent. Only the grandchild holds the connected side. After the gate returns, the test observes whether that exact connection closed. This adds a process-lifetime observation on Windows, where the preceding test only checked that the parent reported a descendant PID. The Unix PID disappearance check remains in the same cases.

The full owned-child library suite passed on macOS, including all three settlement modes, on the updated test. Cargo also successfully checked the test target for x86_64-pc-windows-gnu. The Windows Job Object path still requires execution on a Windows host. [Windows acceptance](windows-marked-tool-gate-audit.md)

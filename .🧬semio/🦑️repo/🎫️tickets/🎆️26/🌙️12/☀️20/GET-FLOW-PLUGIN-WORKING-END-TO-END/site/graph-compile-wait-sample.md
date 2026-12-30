# Graph release compilation and admission sample

Read-only sample of the ticket generated graph-release-dec28.log at 2026-12-28 02:56 UTC. Between process elapsed markers 2030 s and 2630 s (600 s wall elapsed), the log contained 33 Cargo compiling lines, 64 growth requests, 68 one-minute no-growth notices and 68 run-alone fallback notices, 14 warden-held notices, and 682 warning headers. Window boundaries may split requests.

Repeated admission timeouts and continuing compilation are both visible. Multiple units overlap and events lack individual timestamps and rustc completion durations, so the 68 waits cannot be added to wall time and the log cannot quantify an exclusive waiting-versus-compilation split. A reliable attribution requires timestamped per-unit queue and execution spans.

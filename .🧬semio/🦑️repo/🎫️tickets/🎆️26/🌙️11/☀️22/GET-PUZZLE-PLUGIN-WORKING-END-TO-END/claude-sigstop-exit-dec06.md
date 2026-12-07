# SIGSTOP surfaces as exit 147 (2026-12-06)

Root cause: not in the repo process chain. Measured: Bun child_process/Bun.spawn, Rust owner (`wait4`/`waitid(WEXITED|WNOWAIT)`), `timeout`, and plain bash `wait` all ignore a stop and report the real exit 0, also with `repo capacity run` stopped parent-first, child-first or child-only. Only a job-control shell (`set -m`, interactive shells, pty harnesses) waits with WUNTRACED and returns 128+19=147 when ITS direct child is stopped. The warden stops the granted root (the door/owner process, the caller's direct child) together with its tree, so the caller sees 147 although the work finishes after SIGCONT.

Fix: `planWardenSignalsV1` takes `spareRoot`; for subjects of kind `granted` the SIGSTOP/SIGCONT plan leaves the root running and stops the descendants (where the memory is). Cancel signals (SIGTERM/SIGKILL) still reach the root.
Files: warden/🟦️.ts, warden/🔁️loop/🟦️.ts (signalTree, journal members, stopped members), warden/🧪️tests/🟦️.ts (pure plan test + real `set -m` shell test showing a stopped root gives 147, a stopped descendant 0).
Limit: a subject whose root has no descendant is still stopped; a job-control caller of a non-granted kind (a user's own cargo) can still see 147.

# 🗺️ Work Plan: Repo Rust Control Plane

Findings: `baseline-timings.md`, `dispatch-map.md`, `slow-command-profile.md`, `dashboard-audit.md`.

| stream | scope | target |
|---|---|---|
| A claims | claim read path: bounded concurrent store reads + local event index/snapshot; read-only `list`/`who` write no run record | `repo claim list` < 300 ms warm |
| B fleet/doctor | one shared store liveness probe (cached briefly), probes in parallel under one deadline budget, unreachable origins reported not awaited | `repo fleet status` < 1 s, `repo doctor` < 2 s |
| C graph | native Rust `show`, `graph`, `inputs`, `reset` from the sealed generation; find why no generation is sealed and fix | `repo show projects` native, < 200 ms |
| D workspace | port workspace-registry commands (clean, format, lint, commit, micro-commit, …) from bun to native Rust, smallest first | fewer bun routes |
| E dashboard | Tickets, Goals, Claims, Sessions views; remove `bun repo run` shell-out; fleet monitoring | full control plane TUI |
| F startup | read-only query path audit: no run records, no capacity gate, lazy init; `repo bench latency` | every query < 50 ms where local |

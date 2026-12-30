# Interactive service lifecycle recheck

Repo service-host status run `20261228T110139830Z-14967-qipc17` identifies graph-service PID 21435, matching the capacity grant, as running under a launchd owner with an advertised 1800-second idle lifecycle. It reported zero running and waiting work; that alone does not establish an orphan or justify stopping it.

The capacity rows for the long-lived MCP stdio grants identify service PIDs but do not establish their current client connections. The repo dev route identifies these as stdio gateways launched from the MCP configuration; no authoritative per-client disconnection was established in this check. Earlier capacity status reported no idle grants, and the previous zombie census reported none. No additional supported voluntary cleanup was established. See `dwg-voluntary-capacity-release-check.md` and `dwg-82488-admission-recheck.md`.

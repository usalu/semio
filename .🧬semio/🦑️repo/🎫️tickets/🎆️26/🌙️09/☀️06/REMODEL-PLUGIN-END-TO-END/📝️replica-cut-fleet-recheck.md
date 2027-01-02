# Replica cut fleet recheck

At 13:21 UTC on 2027-01-01, repo replica status --local reported ready with a 158 ms heartbeat. The local replica-cut.json mtime stayed at 13:18:41 across two samples 14 seconds apart; its embedded wallMs was about 199 seconds old at the second sample. No fresh window appeared in this short observation, which cannot rule out intermittent refresh. The earlier fleet refusals remain distinct from daemon heartbeat.

The documented enrolled fleet operation repo fleet run cargo check --on=any checks a Cargo workspace with cargo capability, and fleet run accepts --platform=linux-x64. The documentation does not establish that this operation reproduces the exact native 465 selection, nor that any worker currently passes cut and admission checks. No job was submitted. Replica help exposes local status and daemon handover but did not establish a non-disruptive explicit cut-refresh operation; no restart, handover, deployment or config change was made.

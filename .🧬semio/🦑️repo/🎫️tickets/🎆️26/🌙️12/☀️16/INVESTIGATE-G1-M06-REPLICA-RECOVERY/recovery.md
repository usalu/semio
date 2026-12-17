# G1 M06 Replica Recovery

This host identifies as g1-m06 and is logged in. Its replica launch agent was absent from launchd; it was bootstrapped successfully on 2026-12-16. Its boot process reports 11.8 GiB free against a 24 GiB startup floor and is collecting caches before starting the daemon. The daemon was not yet observed running.

The store has retired g1-m06 due to stale-base-write risk. Do not re-admit until the publisher has the stale-base guard at publish level 2 and its tree has safely caught up. The installed repo replica self-check passes but does not establish that guard level. The requested local-prompts-2026-12-16.md was absent from the workspace and searched Documents tree. No retirement or delete confirmations were reversed. Replica status showed 65,411 incoming files waiting and held deletions from g1-m07 and g1-m20.

Next: let disk collection complete, inspect launch agent and replica status, obtain the recovery prompt and current guarded binary, follow safe catch-up and re-admission, and verify mesh and synchronization. Historical logs also indicate launch-agent startup watchdog timeouts and possible macOS Documents access consent.

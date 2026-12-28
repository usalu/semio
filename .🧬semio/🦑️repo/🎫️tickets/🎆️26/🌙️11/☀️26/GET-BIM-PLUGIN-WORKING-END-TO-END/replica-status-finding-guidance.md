# Replica status finding guidance

Read-only inspection of the live health record found pending null and a stale-base-write finding for g1-m15 (count 42); its explanation says one baseless put waits for a later round. The existing status renderer sent every health finding to the same confirmation prompt, while the confirm command only selects publish-paused and apply-quarantined findings. No replica state was changed.

The renderer now presents the finding's own English or German explanation, and appends the relevant confirmation command only to those two delete findings. Root-vacant and unknown findings receive no invented confirmation action.

The schema-neutral JSON vectors cover those cases in both languages; Ajv checks the output action, the complete bilingual catalogue passes its own placeholder validator, and a separate isolated status command reads a synthetic health and heartbeat. Both tests passed in lightweight receipt 20261226T195108456Z-57873-ryirrt.

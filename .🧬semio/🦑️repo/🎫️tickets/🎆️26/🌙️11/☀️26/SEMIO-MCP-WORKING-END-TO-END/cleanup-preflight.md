# Cleanup Preflight

During the active probes, `lsof` showed open handles to `🗑️generated/note-stock-successor.jsonl`, `note-stock-successor.err`, `native-current-shared-root.jsonl` and `native-current-shared-root.err`. No mounted filesystem was listed beneath the ticket. The current Git index listed no tracked files under generated. These are point-in-time observations and must be repeated after all probe and SDK processes exit.

The repository's narrow owner is `repo ticket purge-artifacts 2026/11/26/SEMIO-MCP-WORKING-END-TO-END` for a dry plan, followed by the same command with `--apply` after closure and after writers end. It selects only oversized generated files and folders; ticket close uses the same oversized policy. The complete generated-output selection belongs to `repo clean`, which is workspace-wide rather than ticket-scoped and requires reviewing its dry plan. The ticket-output sweep and purge refuse an open ticket and apply their writer and tracking guards. No cleanup was executed.

The developer inventory retains the two edited wrapper implementations. The previously noted compiler-delivery sender is present in the shared tree with no net change for this ticket and is excluded from closure. Durable ticket reports and scripts live outside generated.

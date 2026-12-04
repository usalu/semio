# Windows dependency stage terminal loss

Windows worker g1-m05 reached dependencies attempt 197, exited 1, and entered the supervisor's existing backoff. Its published primary failure reference is `d72ef1ee`. The stage's own log first reports incomplete Store dependency sync with zero completed binding changes, no unresolved source transition, and no retired whole allocation. The `✏️s` installer then reported 300 seconds without changes, termination, released lease and package reuse on retry.

After that, the owned execution watchdog found PID 61500 absent while its output streams remained open for 6,273 ms. Neither exit nor close had supplied a terminal status. The execution owner closed the streams and classified the unsettled terminal as lost. Its consumer required an owned terminal and reported that generic loss. This shows an actual stall followed by terminal transport loss. It does not show that the installer succeeded, which descendant held each stream, or why it initially stopped progressing. The failed stage footer reported 13,760 MB free on the Windows workspace.

The worker still reports `ready=false`. The existing supervisor has scheduled a retry and the CAD platform watchers have not submitted any signed test. No restart, signal, or second dependency owner was started. The next investigation follows the generic owned terminal and readiness integration without converting an explicitly failed or incomplete capture into a passing child.


## Typed stall and incomplete machine capture

The inner dependency owner throws the typed `dependencies.installer-stalled` timeout after the measured idle limit. The current outer boundary has its rendered text and a separately observed lost terminal. No authenticated typed handoff was found between the two, so the readiness classification was left in failure/backoff.

The separate machine capture API currently accepts a native exit after forcibly closing still-open streams. Its success record carries no partial-output status. A capture-specific refusal is being investigated independently. The existing Windows reaper does not provide an acknowledged enrollment or teardown receipt for this exited parent, so rejecting partial output alone could not prove surviving descendants were reaped.

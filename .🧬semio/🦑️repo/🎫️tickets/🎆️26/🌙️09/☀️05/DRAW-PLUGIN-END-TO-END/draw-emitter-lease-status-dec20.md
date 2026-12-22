# Draw Emitter Lease Status

At 19:48 UTC, the read-only `repo leases status --all` snapshot recorded PID 51845 requesting exclusive `tools:descriptor-emitter:prototype:darwin` at rank 2 while holding shared native-storage mapping rank 7. The violation is explicitly `enforced:false`; it is a real order inversion, not by itself a refusal. The relevant lease store reports no waiters, wait-for edges, or cycles. The PID retains its compiler custody and image leases and is reported as progressing. The current root launch log continues to read Cargo provenance records. The singleton is not listed as a current waiter or holder in this snapshot.

No actual contested singleton or hard failure is established, so no recovery, lease change, or sequencing change is justified on this active held source cut.

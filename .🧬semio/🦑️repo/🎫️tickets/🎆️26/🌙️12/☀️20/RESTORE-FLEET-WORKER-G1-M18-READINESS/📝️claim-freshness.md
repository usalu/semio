# Claim Freshness

The claim query for the green trampoline and worker-status implementation reported no editors but warned that its store read was incomplete, with 16 folders pending and the last complete read four minutes old. It cannot establish exclusive editing. The `repo land` stale-base check also only protects against changes already present in the local tree, so it cannot alone prove that a pending remote replica update will not be overwritten. Per-path replica state needs checking before either file is changed.

A read-only inspection was submitted through `repo tools exec python`; its command remains live in the capacity queue. The capacity gate reports insufficient memory with other work ahead. The job was not restarted or reprioritized.

# Sealed Kernel Promotion Pass

When the door required promotion, the trampoline promoted the door and each selected kernel, then asked each kernel for a new verdict. Explicit promotion always returned `promote` at that second check, so a valid kernel was promoted twice in one invocation. The same extra pass could occur when a sealed startup had no initial door pointer.

The trampoline records entries successfully promoted in the current invocation and reuses a still-readable selected kernel pointer on the immediate second traversal. A missing pointer is promoted again, and the existing coherent-partition repair loop and custody remain unchanged. The per-entry promoter already checks freshness before acquiring its lock and rereads after acquiring it, so no change to overlapping owners or automatic startup was justified.

A schema-backed fixture with an independent SQLite count drove the actual trampoline through a mocked promoter: it failed with three calls for two distinct entries before the change, then passed. A separate test confirms a missing kernel pointer is retried. Seven focused promotion tests passed with 90 assertions, including the existing real isolated fixture promotion tests. The mocked tests intentionally refuse their incomplete partition and do not claim a valid product snapshot. No live promotion, build, service or process was changed.

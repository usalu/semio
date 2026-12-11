# Shared Payload Readers

The canonical payload source now holds a shared native lock on the address sidecar; deletion retains its exclusive lock. Two independent source session tables test reading the same fixture and deletion before and after each reader closes. The cross-process regression also opens and reads the same source in the child.

The language-neutral payload-source fixture specifies two readers and the expected delete outcomes. An independent Python fcntl check on this macOS host admitted two shared descriptors, rejected an exclusive lock with either reader open, and admitted it after both closed. Native Rust regression execution remains pending the existing queued build; host capacity is exhausted. This host check is not a substitute for native regression execution or Windows/Linux verification.

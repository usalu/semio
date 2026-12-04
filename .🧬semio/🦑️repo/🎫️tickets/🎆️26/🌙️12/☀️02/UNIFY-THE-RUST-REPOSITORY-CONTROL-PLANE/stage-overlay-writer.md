# Stage overlay writer

Concurrent tasks share a warm scratch overlay for the same stage. The previous PID-directory lock allowed two operations in the same process to enter together. A second process could also see the newly created lock directory before the PID had been written and remove it. Releasing an older handle then recursively deleted the lock by name, including a newer writer's lock.

The stage command now uses the framework's persistent physical file lock. It takes the writer on an open handle, refuses contention and closes the handle at release. The OS releases that writer when the process exits. The lock filename stays in place. The refusal is available in English and German and accurately reports a busy overlay without inventing a holder PID.

The new nine-step neutral fixture failed against the old implementation when the second writer entered. It passed against the physical lock and an independent SQLite exclusive-transaction oracle. A separate process was refused while the writer was held, acquired it after release, and deliberately exited with its handle open. The next process acquired the same filename. The full macOS stage suite passed 9 tests and 81 assertions, including warm overlay refresh, real staged writes, cancellation and bilingual refusal. Linux and Windows execution of this stage suite are still outstanding.

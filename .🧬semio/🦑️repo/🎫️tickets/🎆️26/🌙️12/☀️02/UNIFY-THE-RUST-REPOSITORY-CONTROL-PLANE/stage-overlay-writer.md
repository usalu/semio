# Stage overlay writer

Concurrent tasks share a warm scratch overlay for the same stage. The previous PID-directory lock allowed two operations in the same process to enter together. A second process could also see the newly created lock directory before the PID had been written and remove it. Releasing an older handle then recursively deleted the lock by name, including a newer writer's lock.

The stage command now uses the framework's persistent physical file lock. It takes the writer on an open handle, refuses contention and closes the handle at release. The OS releases that writer when the process exits. The lock filename stays in place. The refusal is available in English and German and accurately reports a busy overlay without inventing a holder PID.

The new nine-step neutral fixture failed against the old implementation when the second writer entered. It passed against the physical lock and an independent SQLite exclusive-transaction oracle. A separate process was refused while the writer was held, acquired it after release, and deliberately exited with its handle open. The next process acquired the same filename. The full macOS stage suite passed 9 tests and 81 assertions, including warm overlay refresh, real staged writes, cancellation and bilingual refusal. Linux and Windows execution of this stage suite are still outstanding.

## Stage verdicts and recovery

A real Land gate can return a successful process with a list of files it could not verify. The stage command previously reported that result as passed. Other outcomes changed between failed and unverified depending on whether a diagnostic line happened to be present. Stage now reads the structured failures, unverified files and expired grants. An actual test failure takes precedence over an incomplete result. A cancellation observed while the last file runs takes precedence over both. Nine neutral sequences matched independent SQLite results, including mixed outcomes and cancellation on the final file.

An interrupted warm refresh previously left its old cursor published. A follow-up test reproduced the next invocation trusting its journal after the refresh threw. The command now withdraws the cursor before changing the overlay and publishes the successor only after a successful refresh. The next invocation walked the overlay, and the invocation after that resumed incremental updates. The stage suite passed 10 tests with 111 assertions on macOS.

The cursor reader also admitted malformed manifests that the declared JSON schema rejected. It now validates the complete record before replay. Eight neutral cases were checked independently with Ajv. The change-sync suite passed six tests with 1,086 assertions, including the existing exhaustive decision-table comparison. Invalid stored metadata takes the existing full-refresh path.

Stage now forwards the requested language and progress callback to the underlying test gate. Staged and landing runs use the same renderer for incomplete outcomes. An English/German fixture reproduced an unverified verdict with no explanation. After the change, each locale named the missing compiler, expired grant and holder, and delivered live notices to the caller. All 11 stage tests passed with 123 assertions.

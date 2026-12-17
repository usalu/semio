# Matrix Live Cargo Settlement

A read-only process sample found matrix PID 64374 running `./📜️script.ts dev process-matrix` and four Cargo children operating on manifests inside its staged capture `/Users/ueli/.l/3f08/c/.t64374-b5a0fd2b`. Approximately 40 seconds later, the child PIDs and manifest paths had advanced from norm/CAD entries to imperative/playbook entries. This establishes progress at those observations, not eventual completion.

The staged tree contained 193 observed `Cargo.lock` files with sibling `Cargo.toml` files. The default snapshot settler enumerates all such roots outside its excluded folders, with maximum concurrency four; a memo hit can avoid a Cargo subprocess, so the count is not a forecast of the number of child executions or remaining time. It checks and, if needed, updates staged locks offline, then hashes any changed staged files. Failure can be reported as unsettled under the default non-strict mode. An unavailable offline dependency or concurrent source churn can therefore affect completion; this sample did not read child errors or establish any particular blocker.

This was before a sealed snapshot or a proven Hub/browser run. The matrix's existing session output was not consumed, and no process was signalled or restarted.

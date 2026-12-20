# Sealed Capture Structure

The recorded repeated `moved` path was a stale negative directory observation in the on-disk source memo. The preflight and dependency memo files recorded the diagnostics schema directory as absent before it was created. A direct fresh authorizer capture observed the actual directory and its JSON file. When the authorizer held proven bytes around an unrelated torn source it correctly did not rewrite the memo, but the promoter independently reread that older memo as the new candidate's structure, making every comparison report the already-present directory as moved.

The authorizer now attaches its own observed structure to fresh memo-enabled captures and to verified memo replays. The promoter uses only that capture-bound structure and refuses an incomplete one; it does not read a later or older memo to supply candidate authority. Existing file and directory rechecks remain in force.

A focused regression failed before the repair and passed afterward: two tests and 11 assertions cover a held source with a stale absent memo, SQLite comparison of the actual directory fact, warm memo replay, post-capture directory drift and missing required source refusal. The shared-generation suite passed four tests and 40 assertions. No stale memo was mutated, no authored asset was moved, and no Cargo build was started.

The real candidate-bound-structure promotion advanced the live preflight slice past the formerly repeated diagnostics-schema false drift. Its log records a separate missing land JSON-reach import and incomplete shared-worktree daemon schema declarations; the legitimate promotion held the affected importer and daemon-related files at their proven bytes. Other slices and the dependency installation were still in progress at this observation.

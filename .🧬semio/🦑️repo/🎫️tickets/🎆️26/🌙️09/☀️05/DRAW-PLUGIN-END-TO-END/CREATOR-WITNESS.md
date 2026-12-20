# Recovered Creator Witness Review

The shared worktree already contained the recovered creator witness implementation, its schema, and fixtures when inspected. The focused witness test passed: 3 tests and 16 assertions, including AJV schema validation as an independent oracle. It tests fabricated evidence and custody rejection, but does not exercise a live recovered claim or valid original, present, and absent retirement phases.

The capture checks the original sidecar stamp within the recovered callback. The persisted witness records the sidecar digest and directory identities, but verification does not bind the sidecar inode; identical-byte replacement is therefore not distinguished. Whether durable custody permits that requires the retirement protocol owner to determine. No custody was widened and no receipts were fabricated.

# Observed Tree Blob Search

Read-only bounded search of local observed Git trees. Candidate blobs were located using named path segments and read through Git, then checked by SHA-256. Missing trees, inaccessible objects, unobserved states, skipped candidates and other stores are not covered.

Trees: 4748; parse errors: 0

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs`: 1 candidate IDs, 1 readable blobs, 0 matches
- `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🧪️tests/recovery-child.rs`: 0 candidate IDs, 0 readable blobs, 0 matches
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/🦀️.rs`: 1 candidate IDs, 1 readable blobs, 0 matches
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧮️units/zones-none-admission.rs`: 0 candidate IDs, 0 readable blobs, 0 matches

## Matched Digests

- `2a3a4a505297d3aac67ecb71d63ecb84bbbeefd78cf130ca0bfa33180f4f1f4c`: []
- `500acb5fb7dcb3f09793e6b3c89160c345cfca96b0a83dad5bd2c6a665503ac0`: []
- `5c7bde517a81aa7ff3f6d70af2900a987bb27ac8439b4bf05bd5f4903291f200`: []
- `7f4dc4f4b7f6abe54a6417a2bf08732f272c490b6ebd03d39d86b757f06ebc4e`: []
- `84178a877ffd1aa1e70d24ee6dadb663adb2c4ebf3c7cd9f403794f77ea31373`: []


## Remote retained-directory access, 20:15 UTC

The fleet mesh gate implements `listing` and `read` with the same path verdict: `.cache` and `.git` are protected roots, and symlinks are refused. Remote retained recovery directories therefore cannot be inspected through this authorized interface. Current-file peer searches do not establish whether those directories hold any of the five unmatched historical digests; no attempt was made to bypass the boundary.

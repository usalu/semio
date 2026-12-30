# Historical Git Content Search

Read-only search of at most 12 commits per path from the locally available refs. Only matching source content proves a copy. Missing, unreachable, and unexamined histories remain unverified.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs`: checked 9 commits; matched none
- `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🧪️tests/recovery-child.rs`: checked 0 commits; matched none
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/🦀️.rs`: checked 11 commits; matched none
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧮️units/zones-none-admission.rs`: checked 0 commits; matched none

At 20:16 a read-only Git object count reported 5,659,143 packed objects across three packs and 23,478 loose objects. The path-limited history above returned fewer than its 12-commit limit for each path. The full packed-object content has not been exhaustively hashed; doing so concurrently with native setup would compete with active fleet work. Git also reported one temporary garbage file, which was left untouched.


At 21:54 read-only `git count-objects -v` reported 5,659,143 packed objects in three packs totalling approximately 16.7 GiB, and 23,478 loose objects. A garbage temporary file was reported; it was not modified. The packed-object population has not been exhaustively hashed, so the five unmatched notice digests remain unverified.

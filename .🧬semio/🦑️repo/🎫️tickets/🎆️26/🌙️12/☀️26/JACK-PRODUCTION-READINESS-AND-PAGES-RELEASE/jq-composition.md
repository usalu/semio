# jq stage composition

`🗑️generated/jq` is a cumulative successor containing `jo` plus the Flow browser-tools changes from `bt`. It supersedes `jo`; `jo` does not depend on `jq`, and `jq` has no `after` entry because it already contains the `jo` files. Use `jq` as the single candidate for official tests and eventual landing, rather than applying `jo` after it.

The audit verified all 29 combined recorded bases against the current live files. It required the `bt` tree to contain exactly four paths and checked its implementation and schema as the declared deltas from `jo`, and its fixture and test as the declared deltas from live. `jq` contains 32 byte-identical `jo` files and the four byte-identical `bt` files, including the two overlapping implementation and schema replacements. Both `jo` deletions are retained and neither deleted file appears in either source tree. The longest absolute path is 249 characters.

After composition, `verify-jq.ts` rechecked stage bytes, live bases, deletion list and path lengths. Stage manifest SHA-256 values: `jo` `84d15c6977f0beb5405b2be85c90e0dbb6cc800734d28f6a5448bb4a4cbf2626`; `bt` `a88483be7fd84a5aebc1177656e6cc2ae3c4f3025e0b27238ce4d50e88b484a3`; `jq` `a849c5b9ee1a8bd3d72e05e29fe601201c68f41e406ef71d2fbfc5b4438d4389`. Source stages were not modified. No overlay, compiler, official test or landing was started for `jq`.

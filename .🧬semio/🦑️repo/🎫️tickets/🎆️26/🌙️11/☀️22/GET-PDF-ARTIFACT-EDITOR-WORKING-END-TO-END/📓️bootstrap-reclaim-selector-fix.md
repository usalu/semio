# Bootstrap Reclaim Selector Fix

The automatic Rust reclaim selector read automaticRustReclaim from the bootstrap protocol schema, where it was absent. Its unconditional length access threw for every command, including the catalog build. The protocol now declares the exact two-word reclaim vector.

A direct pre-fix invocation reproduced the TypeError. The new language-neutral cases cover the exact reclaim, the ordinary catalog target, an extra argument and empty arguments; the Bun test compares both selector functions with an independent SQLite JSON query. The focused test passed one test and 12 assertions. A sealed promotion remains necessary before a normal build can observe the updated schema.

A first test attempt used a top-level test operand and triggered an automatic runtime-kernel promotion; it was interrupted. The successful focused test ran via the light Bun front door without initiating another promotion.

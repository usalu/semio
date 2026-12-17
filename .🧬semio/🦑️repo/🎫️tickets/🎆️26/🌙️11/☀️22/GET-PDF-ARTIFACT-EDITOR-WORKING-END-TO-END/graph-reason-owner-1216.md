# Graph unsupported reason comparison

Local fleet bootstrap `20261216T220112038Z-54010-kekn68` compiled the Go unit planner from retained source `7e84db722f11`, then failed graph-reader E0432 because `public_catalogue` reexported `unsupported_reason_is` while the documents owner lacked it. The live query calls this predicate for `stale-for-output` before resealing.

The documents owner now compares the existing thread-local reason without taking it. A native unit test records the reason, checks matching and nonmatching values, and verifies that the subsequent take receives the original reason. The ticket's SQLite-backed structural check failed before the change in `20261216T221158584Z-79654-dp3kwv` and passed in `20261216T221210161Z-80336-k1kzr2`. Native compilation and execution of the new Rust test remain pending.

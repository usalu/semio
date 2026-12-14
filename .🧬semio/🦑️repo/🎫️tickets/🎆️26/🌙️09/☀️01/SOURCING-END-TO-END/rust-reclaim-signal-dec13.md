# Rust Image Reclaim Signal Custody

The bounded native image runner issues a derived cancellation signal. Passing that signal beside the parent issued control made owned capture refuse the command before execution, so the observed error was a systematic mismatch rather than evidence of a canceled compaction.

The five image maintenance paths now use the existing issued child command ports, retain the image and ledger leases until command settlement, and retain the established cleanup runner. The command runner contains each attempt in an issued child scope so an expected image-command failure can be returned to the reclaim decision without closing its parent Original. Parent cancellation still propagates; no storage or collector operation was invoked in this verification.

The signal law initially failed on the five direct-control sites and now passes 2 tests, 7 assertions (run 20261213T024201960Z-36167-x20bz4). The real fair-writer Rust wait fixture, including inventory refusal, cleanup, timeout and cancellation, passes 2 tests, 326 assertions (run 20261213T024144495Z-35907-mchesd). Its extraction harness was updated to include the actual command ports and issued-control functions. Source limits passed for maintenance.

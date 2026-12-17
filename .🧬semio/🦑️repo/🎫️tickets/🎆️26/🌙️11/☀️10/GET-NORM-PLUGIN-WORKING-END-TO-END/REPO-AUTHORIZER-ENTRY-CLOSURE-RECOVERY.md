# Native build bootstrap entry closure recovery

The repo self-reinstall attempt stopped before install with exit 75 because the live capture authorizer lacked `requireNxAuthorizerEntrySitesDeclaredV1`. Its focused import tests also failed to link that guard and `requireNxAuthorizerWorkerRolesDispatchedV1` in run `20261213T205836970Z-43812-3rjmqc`.

The exact earlier owner in the local lost directory had SHA-256 `14d6951e77f1cc9a52fbd9c135dee0b758ffb857853cb9c0770932e7e52ad458`. Compared with the current preimage, its only hunks concerned the computed entry guard, literal entry closure following, partition entry boundary and worker dispatch guard. The current schema still declares the computed entry roster, and the current imported parser and command-selection schema provide the dependencies. Run `20261213T205858183Z-44111-6v2dk3` restored those exact bytes after checking live SHA, mtime and paused synchronization. The preimage is retained privately.

The entry-closure, worker-dispatch and independent TypeScript parser suites passed eight cases and 60 assertions in `20261213T205902373Z-44183-yhbqx3`. This verifies the compiler capture behavior on its cases. Successful full live promotion and installation remain unverified. No global installation was requested by this change.

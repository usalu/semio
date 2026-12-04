# Automatic cache collector bootstrap route

## Reproduction

The running CAD graph worker reached optional quota pressure and wrote the graph collector stamp. Its detached child put `--repo` at the head of the command. The real stand-alone repository launcher interpreted that token as a native-only command and exited 2 before cache collection. Its production log contains the same refusal.

With the installed stand-alone binary and a working directory outside the checkout, the captured argument vector returned the same exit 2 with the help flag. Passing the checkout through the existing root environment variables and beginning the argument vector with `cache gc` returned exit 0 and displayed the graph collector command help. The probe performed no collection.

## Fix and verified behavior

The shared background cache command uses the existing bootstrap root-binding helper. It preserves the exact checkout, fixed command-prefix arguments and caller-selected repository binary. The collector still sanitizes its environment and receives a new top-level invocation. The same command construction now covers Graph, products, Nx, budget sweep and idle maintenance.

The pre-fix focused tests reproduced the mismatched argv and missing child root. The final focused run passed 27 tests and 586 assertions across the actual detached process, Graph/Nx launch and reclaim, budget sweep, idle cancellation and shared bootstrap route. The new neutral dispatch vectors include a Windows path and are cross-checked by SQLite. The real installed launcher reproduction independently establishes the routing behavior on this host.

The existing live graph worker loaded its implementation before this change. The graph-only manual owner remains in admission and has supplied no retirement verdict. The source change addresses future detached launch routing. Automatic reclamation, fresh platform execution and a validated process-replacement restore are separate pending evidence.

## Prevent duplicate admission

Live processes 57670 and 72397 came through the corrected bootstrap route and reached capacity admission while the older graph-only command 98439 was queued. The collection lease was previously acquired after capacity, so it could not prevent these repeated reservations. The public build door now takes a checkout-scoped nonblocking admission lease for the exact background graph collection before entering capacity. Collection retains its existing writer and partition ownership checks. Foreground collection, dry runs and other cache areas do not take this extra queue lease.

The neutral selection vectors passed an independent SQLite comparison. A real SQLite lease test verifies same-checkout exclusion, a separate checkout proceeding, and release allowing the next invocation. A separate child ran the public build door with an existing admission lease and returned before capacity. The focused run passed 21 tests and 169 assertions. Existing running processes predate this change.

The live detached PID 93979 held the new exclusive admission lease while waiting for capacity, establishing that the route reached the new guard in production. An older manually submitted command, PID 98439, was still queued and had no collection child. I cancelled that duplicate through its owned tool session after rechecking the automatic owner. Its log recorded capacity cancellation and no collection. No automatic process was signalled and no retired bytes are attributed to the cancelled command.

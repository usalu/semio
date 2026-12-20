# Native Host Capacity Unreachable Publication

The native gate kept the unreachable start time only in its pending process while the schema and queue policy read `unreachableSinceMs` from each serialized waiter. The TypeScript gate publishes and clears that field. Consequently other native or TypeScript waiters could not observe a native queue head becoming unreachable, so the existing bounded queue yield could not apply.

The native gate now conditionally revises its own waiter under the existing ledger lock when that timestamp starts or clears. The ledger requires the current serialized record to match and permits only the timestamp to change; the owner retains the revised record for admission, heartbeat and cancellation cleanup. The change leaves admission floors, queue timing and cancellation checkpoints intact.

The ledger regression covers identity fencing, stale ownership, timestamp addition and removal. The native selection regression checks visibility through a new roster and clearing. Existing language-neutral unreachable-head vectors passed against the independent TypeScript evaluator and its oracle: 2 tests, 15 assertions, run `20261220T160119777Z-52562-kpuz0c`. Native tests remain unexecuted because the live playground owns the governed build resources; they must run with the normal managed Rust checks once capacity is available.

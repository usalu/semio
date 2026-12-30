# Descriptor pair lease recovery

The module `🖨️describe/🔒️pair-lease/🟦️.ts` was absent from live checkout and frozen cuts `3b4b5ac2983d` and `87acdb56a751` when checked. It appeared in the live checkout from concurrent work before any edit. It wraps the descriptor publication body in an exclusive `artifact:` resource lease keyed by the physical owner path, with the caller signal and control.

A direct Bun bundle of `🏗️build/🧩️driver-stages/🟦️.ts` succeeds after the module appeared, with four duplicate-key warnings and no unresolved imports. The ticket-local `pair-lease.test.ts` passes four assertions: same-owner publication bodies serialize and a failed body releases the lease for a successor. Short ticket-local generated paths keep the test below the path length limit. A new source capture is required to include the landed file.

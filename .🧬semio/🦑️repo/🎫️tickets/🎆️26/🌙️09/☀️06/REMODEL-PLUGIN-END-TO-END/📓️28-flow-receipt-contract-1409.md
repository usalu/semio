# Flow receipt and scheduler outcome contract

The Flow publishers and readers already used the same receipt-reference
shape, but the owner exposed it only under a private type. The issuer
now exports the named type its callers import. The scheduler's direct
Flow lookup now accepts the optional outcome that its actual rows
carry. It still refuses repeated direct producer identities, including
a repeated identity where one row has no outcome.

The restored neutral publication roster exercises the declared reference
shape with Ajv. The outcome cases include an omitted field for another
task and for the selected producer, with SQLite as an independent
selection oracle. The stale test import now exercises the current
parent-settled outcome gate and checks that fabricated data cannot run
its body. All five tests pass. The scoped release entry TypeScript check
also exits zero. These results validate the selected contracts, not a
full delegated site release.

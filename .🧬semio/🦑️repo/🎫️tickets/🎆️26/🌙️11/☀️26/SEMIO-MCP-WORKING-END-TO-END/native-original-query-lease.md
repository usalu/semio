# Original Query Actor Lease

Mounted the interpreter's Source-bound query actor lease with an owned host interface. Admission requires the real Source and a trusted authority, bounds UTF-8 actor bytes, and pays for the retained allocation. Each actor borrow and retirement turn checks the original Source and causal epoch. Retirement clears the actor buffer and pays for returning its allocation before the boxed lease can be dropped. The Hub's verified query evidence implements the authority interface using its authenticated live socket actor; the evidence must be revalidated and retained through lease retirement.

The language-neutral actor cases and schema passed independent Ajv and SQLite validation (five assertions). A Rust fixture covers foreign Source refusal and insufficient retirement grant, but the interpreter and Hub changes have not been compiled under the shared capacity constraint. No guest invocation or live read route is wired, and no WIT or ABI was changed.

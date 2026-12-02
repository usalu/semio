# Warden Growth Grant Accounting

The warden currently chooses the reservation at a subject PID before considering an ancestor. A cargo-growth grant is supplementary and its `unit-growth:<parent id>` label identifies the original grant. In the observed case this made a 747 MB child appear 688 MB over a 59 MB grant, hiding its 1789 MB parent reservation.

The candidate reads that label only for cargo-growth, verifies the referenced grant belongs to an ancestor, and combines those linked amounts for the child and the parent tree. Independent nested grants retain their own budgets. The ticket-local replay evaluates the live and modified pure source in memory and checks arithmetic with SQLite; it does not edit the live warden.

`repo tools exec --light bun -- <ticket>/warden-growth-check.ts`: current source suspends the child; the candidate does not; an independently granted over-budget subject remains suspendable. `repo tools exec --light bun -- test ./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🛟️grant-shelter/🟦️.test.ts`: 5 passed.

The running loop checks its code digest every 60 seconds; a changed watched source initiates successor handover and the retiring process resumes its suspended subjects in its finalizer. After authorization, the live pure module and grant reader were updated and the permanent regression and existing grant-shelter suite passed together: 7 tests, 34 assertions. No manual restart or signal was issued.

# Scheduler Duplex Wire Fixture

The TypeScript duplex fixture sent a queued verdict without the required `progress` field. It now sends `progress: 0`, matching the current scheduler wire contract and the Rust duplex fixture. Parser tests that deliberately reject a bare queued verdict remain unchanged.

A real-scheduler probe was prepared against the existing scheduler artifact without building Rust. It could not start: `repo tools exec --light` failed during repository door startup on the missing `🏃️process/🪓️termination/🪢️adopt/🟦️.ts` import from owned-execution/capture (run `20261217T002614357Z-10328-zvuecw`). Therefore neither admitted nor refusal behavior has been verified by this probe yet.

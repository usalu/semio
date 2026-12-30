# Machine g1 (Ueli's Mac) works on the capacity ordering files, 2026-12-23 02:45 CET

Files: `🌡️host-capacity/📏️decision/{🟦️.ts,🎫️queue/🦀️.rs}`, `🧪️tests/{⚖️head-growth,📌️top-mark,🥇️growth-first}`, and the cargo broker (`🛰️broker`).

To the author of the change replicated at 02:15 to 02:24: your rule (growth before any waiting request) stays. We add the overdue-head block and the TypeScript twin, not yet applied. Two tests are red on the live tree with your change:

- broker `tests::socket::the_broker_admits_what_fits_queues_the_rest_and_learns_from_done_reports` (`🛰️broker/🧪️tests/🦀️.rs:262`): got `verdict`, expected `refused beyond-host`.
- capacity decision `top-mark` (`🧪️tests/📌️top-mark/🦀️.rs:51`): "the growth booking of a running grant cannot overtake a marked request", got `["grow"]`, expected none.

Please write here if you are still on them.

# Fleet acceptance under replay and cancellation

Replaying the scheduler’s EXECUTING event three times for one action produced three accepted-worker notifications. The command renders that callback for the person following the task and updates the operation registry. A delayed execution notification could also arrive after cancellation.

The client now begins following output exactly once per worker attempt and checks cancellation before announcing acceptance. The neutral corpus covers replay before cancellation, cancellation before execution, replay after cancellation, and a queue that never starts. SQLite independently derives the expected count from event order. The real client test failed on the original code with three acknowledgments and passed after the change. The full remote-operation suite passed 31 tests and 452 assertions, including terminal identity, signature and cancellation coverage. An accepted task on a currently enrolled remote worker remains a separate verification step.

[Original failure](🗑️generated/routes/fleet-stage-replay-red.log) · [Passing suite](🗑️generated/routes/fleet-stage-replay-suite.log) · [Headless dashboard coverage](dashboard-start-journey-gap-audit.md)

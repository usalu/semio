# CAD graph capacity retry windows

Authenticated Hub had repeated the same measured admission after an earlier graph worker exceeded its grant. Each wait kept the same capacity request and minimum, even though no new worker ran between cuts. Dev was waiting for the same graph pool during the observed retries.

The graph pool now remembers each expired capacity request only until it starts its next real worker. Identity includes the checked memory scope, parent grant, requested amount, minimum, measured booking floor, and reduced-request flag. The existing narrower-cut and run-alone path can reuse the expired decision without queuing an identical broker wait. Different capacity requests still get their own window. Caller cancellation still takes precedence, broker refusals retain their existing handling, and run-alone still goes through the capacity broker.

The regression reproduced six identical timed waits before the change. It passed afterward with one timed wait followed by the existing run-alone admission. A second neutral case changes the requested amount while preserving the previous floor and verifies a new wait for that request. The complete grant-floor suite passed 10 tests and 108 assertions with its independent Python oracle. The adjacent grant-growth and worker-scope suites passed 18 tests and 104 assertions.

The live Dev and authenticated Hub requests predate this edit. They remain under their current process owners and do not establish adoption of the new source. Dev resumed real graph inventory and recorded more than 104,000 distinct source observations. Its HTTP listener has yet to open.

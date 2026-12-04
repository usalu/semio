# Slice Run-Alone Watchdog Investigation

The recorded two-file native Windows run timed out at 30 seconds in the run-alone test without an assertion or stack trace. The focused run now passes in isolation (1 pass, about 1.22 seconds). Repeating the same two-file sequence passes all 18 tests (run-alone about 1.16 seconds; 101 assertions). No production or test source was changed; the observed timeout is not explained by this evidence.

The test waits without a separate bound for its original run after sending done to the most recently created fake worker. If that worker had already settled, the event would be ignored, potentially hiding the point of failure until the test timeout. Its fake-worker harness also inherits real Windows child-process enumeration. These are potential sources of nondeterminism, not proven causes of the recorded failure.

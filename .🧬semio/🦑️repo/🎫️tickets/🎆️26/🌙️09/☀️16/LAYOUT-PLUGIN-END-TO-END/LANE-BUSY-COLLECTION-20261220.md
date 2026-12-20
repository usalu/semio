# Lane Busy Collection

The existing lane-busy regression reproduced two failures: collection accepted a lane whose compiler lock was held, and whole-lane removal deleted that isolated fixture. The canonical collector now invokes the existing cross-platform busy probe under the lane claim, releases the claim if the probe fails, and repeats liveness, restart-hold and busy checks immediately before removal after the retention callback. Existing compiler-lock and process-census ports are injectable for isolated tests.

The focused suite went from 3 passed/2 failed to 7 passed/0 failed with 23 assertions, including a real temporary-process census, a newly held lane during the retention callback, and claim release after probe failure. Only temporary test lanes were touched; no live compiler lane or image was modified.

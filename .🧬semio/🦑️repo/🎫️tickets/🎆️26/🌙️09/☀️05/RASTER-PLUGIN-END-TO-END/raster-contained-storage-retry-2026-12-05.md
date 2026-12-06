# Component Storage Retry Keeps Original Admission

The fresh React launch on cut `46bcd888ce8d6bdd8e04b3833dababcc51ddfdff47e0d058c1a39f13cbf61f9e` entered the normal boot pipeline. Its compiler preflight needed 8,663 MiB and saw 7,423 MiB on the attributed writer. The first attempt produced a typed shortfall. The existing retry re-entered the same held cut, but failed before a second driver was created because the tracked first failure had already closed Original admission.

Each storage-retry attempt now runs inside the existing contained issued resource control, including opening the dependency and compiler stores. The completed failure closes the attempt’s custody and returns to the parent as a value, leaving the Original open. The retry chooses a lane with the measured minimum under the same held cut. Parent cancellation still ends the operation. Unattributed failures still use the backing recovery path, and unrelated failures propagate without a retry.

The tracked-operation test reproduced the actual closed-admission failure before the change. It passed afterward with a second lane request of 9,084,140,232 bytes and a subsequent operation still admitted by the same Original. Independent SQLite confirmed the two requested minimums. The full storage gate suite passed 27 tests and 1,028 assertions. Eleven adjacent custody and six prepared launcher tests passed, with 283 assertions. A normal React launch with the containment change is running.

[Prepared boot call trace](react-prepared-storage-retry-audit.md)

The normal React launcher on cut `33aecbfa0bef185aa0aeeaf7cde4d0cddbd372fc20eec458292d19f001ccf0eb` reproduced the storage refusal in `p30daf7`, with 7,430 MiB left. This time the Original stayed open. The same invocation opened a second build generation in lane `p582652` and completed source admission for all 1,016 units there. The second pass is the live exercise of the containment change.

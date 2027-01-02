# Live stock acceptance preparation

The count and resident stock probes identify the newly created numbered run by excluding status keys present before Start. The count probe sets the existing 3D stall and work limits, and rechecks the same run if a quantity assertion fails, reporting an early finish as inconclusive. The resident probe retains its add and delete checks for part and stock kinds. Both record samples of the same numbered Running status around each operation; the samples do not establish continuous status between panel visits.

Playwright synthetic tests cover 2D and 3D count changes and restoration, early completion during a count change, 2D and 3D part and stock add and delete, a stale prior status, completion, and paused rejection. These tests exercise the observation code only; they do not prove mounted product behavior or solver propagation. The native release build and mounted browser acceptance remain pending.

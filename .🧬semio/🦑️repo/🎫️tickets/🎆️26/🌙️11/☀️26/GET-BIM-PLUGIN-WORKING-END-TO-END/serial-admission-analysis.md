# Serial Admission Analysis

The observed stdio binary mutation compiler eventually launched and the build advanced from 764 to 765 compiled units. Live process inspection showed the actual rustc child of the unit scheduler. A launcher deadlock was not established.

In the pinned admission implementation, the stall watchdog sets `forced` at 90 seconds and immediately emits a message saying the unit runs alone now. `schedule` still calls `availableFor`: without a qualifying parent reservation, or for a managed WASM cdylib that requires physical room, `availableAdmissionV1` only grants a forced idle unit after its separate 180-second wait threshold, with calm warden and no active swap. Thus the 99-second message is premature and the logged holds at 121 and 151 seconds are consistent with that code. The run started on a subsequent poll, consistent with the wait bound; the exact parent reservation and request type were not independently observed.

The safe follow-up is to change the watchdog wording to indicate selection for serial rescue pending the host gate, and add an integration test covering stall and availability thresholds separately. Do not remove the physical or swap checks based only on the misleading message. No production files were changed and no build was started for this inspection.

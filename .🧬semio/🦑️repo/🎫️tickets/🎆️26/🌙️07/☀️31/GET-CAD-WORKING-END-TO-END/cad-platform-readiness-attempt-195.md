# CAD platform readiness attempt 195

The fresh Windows g1-m05 receipt reports tools attempt 195 failed with exit 1 and backoff. Its concrete new fault is `EBUSY` on the atomic rename of a host-capacity grant formatting file (reference bfae4c09), in the gate status `writeJson` → `writeGrantV1` → `withHostCapacityV1` stack. The receipt does not establish that Windows is ready.

Linux g1-m04 remains in workspace attempt 49 under an enforcing host-warden hold and is not ready. This sample found no new devcontainer admission receipt. No submissions or remote changes were made.

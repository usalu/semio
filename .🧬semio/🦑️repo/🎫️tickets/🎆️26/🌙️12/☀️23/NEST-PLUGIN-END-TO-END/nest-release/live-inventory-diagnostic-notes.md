# Live inventory diagnostic

The live stock count probe now changes and restores the Cabinet Panels Back panel quantity in 2D as well as the existing stock and 3D checks. The separate `--live-stock-kind` probe checks add and delete of `stock-1` in 2D and `container-1` in 3D against one numbered Running status. It reuses the resident probe and records completion before an assertion as inconclusive. The source defines the corresponding tree keys and next-free IDs; the probes assume the selected examples have no such IDs and that the run remains active long enough.

Node syntax checks passed for all five changed scripts. The Playwright synthetic resident probe passed the existing part case and both new stock-kind cases, plus early completion and paused rejection. These tests use synthetic markup and do not verify the mounted product, live solver propagation, or 2D part-count browser behavior. No release build or mounted browser run was performed.

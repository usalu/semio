# 📊 Warm Retry Cache and Disk Admission

At the check, host free space was 44.04 GiB and swap in use was about 555 MiB. The 3,072 MB retry was queued under warn pressure. The previous component run report no longer exists, and the shared Rust lane directory \`.cache/b/r/m/u/l\` was empty; its prior Cargo lane artifacts are not present there. The shared unit cache remains: its latest 10:31 UTC retention record reported 1,471 live entries, zero stale and zero retired. Earlier sweeps retired entries for changed externs and source inputs. These observations cannot establish how many of the 548 previously compiled artifacts remain reusable; the new build's cache-hit report is the evidence for that.

The component admission policy reserves 2 GiB and credits 50% of backing-image slack against the planned batches. A current statfs sample gave 13.26 GiB allocated backing versus 54.28 GiB inner used; the code's max(0, allocated minus inner used) therefore yields zero slack credit. At 44.04 GiB free, the prior 45.43 GiB planned amount plus 2 GiB reserve would be about 3.39 GiB short. That is a conditional comparison, not a prediction: the new batch plan and present-output credit may differ, and available space can change before admission. The driver asks its lease-aware collector to reclaim the measured shortfall before refusing.

No build was started and no cache was changed.

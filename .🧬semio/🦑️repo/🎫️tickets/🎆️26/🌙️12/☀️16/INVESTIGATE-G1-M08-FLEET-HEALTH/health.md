# Local Fleet Recovery

The host name ending in 08 maps to replica origin g1-m11, as confirmed by the local prompt and `repo replica status`. The replica was running but retired by g1-server for stale-base-write, with 14,579 incoming events and 15,221 lost notices. Do not lift retirement or publish the stale tree.

Restarted `tech.semio.fleet.replica` with launchctl. The boot stage again started the same installed native replica binary; mesh launch agent is absent and localhost port 22977 is closed. Provisioning is the next prescribed step, but `sudo -n true` reports a password is required. After provisioning, perform the prescribed receive-only rebaseline, install repo and verify signed roster and mesh probes.

Fleet worker telemetry calls this machine g1-m08 and reported 18.58 GiB free, but local `df` reported 34 GiB and replica status 31.5 GiB, above the 24 GiB warning. A dry-run collection timed out; no cache was deleted. The worker reports working. Fleet status also reported scheduler 401 and an m07 corrupt event segment; these were not repaired here.

## Provisioning follow-up

Provisioning ran on 2026-12-16 and exited 4 after reporting a possible macOS Documents consent problem. It refused to replace boot version 44 with different same-version source. The replica LaunchAgent was unloaded after provisioning; bootstrapped it in gui/501 and it started a native daemon. Its log shows a fleet-directed restart from g1-m16, and an attempt to update to pinned boot 45 refused as incomplete because the installing program differs from the source directory. Replica status reports daemon running and origin still retired; mesh service and port 22977 remain absent. No receive-only rebaseline marker was found. Do not clear retirement or assume convergence from the old convergence record. Further repair must resolve the boot update and establish receive-only rebaseline before reinstalling and verifying the mesh.

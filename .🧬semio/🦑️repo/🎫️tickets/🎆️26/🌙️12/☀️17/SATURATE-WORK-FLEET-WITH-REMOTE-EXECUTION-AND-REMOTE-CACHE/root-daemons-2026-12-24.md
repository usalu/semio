# 🩻️ Root daemons: nesessionmanager and mds_stores (2026-12-24, 07:50)

## Sizes (`top` footprint)
| machine | uptime | nesessionmanager | mds_stores | fseventsd | network extensions |
|---|---|---|---|---|---|
| hub | 7 d 16 h | 11 GB (all compressed) | 3.9 GB | 7 MB | Cisco Secure Client socket filter, Logitech HID filter, two camera extensions |
| g1-m11 | 13 h | 3.6 MB (running 19 min) | 47 MB | 8 MB | none |
| g1-m16 | 3 h | not among the 400 largest | 20 MB | 6 MB | none |

Only these two workers answered; the others refused the read-only run (no headroom, stale setup, held stage, or "scheduler has no registration"). Both rebooted recently, so long-running workers are not covered. From the warden records: g1-m08 has `fseventsd` at 4.4 GB, restart refused. The daemon watch does not watch `nesessionmanager`; its history belongs in the health record.

## nesessionmanager: why
* Rate: 11 GB in 7.7 days is about 1.4 GB per day (60 MB per hour) on average since boot. There is one size per day only, at gigabyte precision, so whether it grows now is not measured.
* Not proven: the hub runs a Cisco socket filter and serves the shared cache (about 470000 blob hits in one hour). A filter that sees every connection is the likely place for a per-connection leak. The workers have no network extension, which fits their small size, but their uptime is short.
* Next: read its size from the health record over days; no restart.

## mds_stores: what Spotlight indexes
* `/Users/Shared/semio-store/v1/blobs` answers about 1.16 million items on the hub (`mdfind` by modification date), origins 9500, fleet 32000. Repo caches under `.cache` are hidden folders or volumes with indexing disabled and did not show up.
* The workers mount the store and do not hold it, which fits their 20 to 47 MB.
* A folder exclusion that code can set is not verified: a probe with plain, `.metadata_never_index`, `.noindex` and hidden folders was inconclusive (at load 92 not even the plain folder was indexed). Renaming the store path touches the whole fleet. No stage made.
* Certain and immediate, needs the user: System Settings > Spotlight > Search Privacy, add `/Users/Shared/semio-store`, then, after a worker has had the restart without harm, `sudo killall mds_stores`.

## Incident 07:42 (read this first)
The hub's `nesessionmanager` was restarted by hand with `sudo killall nesessionmanager`, on the advice of this work. From that second the hub's `nfsd` answered nothing (`nfsstat -s` frozen, connections still established), all workers lost the store and left the scheduler for more than 12 minutes. **Never restart `nesessionmanager`**: it is in no sudoers proposal, no automatic repair and no plan. The advice here before (a sudoers entry and a one-off `killall`) is withdrawn, and so is stage `daemon-nesession-stage` (renamed `daemon-nesession-WITHDRAWN-do-not-land`).

Rule: a system service is restarted first on one worker, never first on the hub. This also holds for `killall mds_stores` above: not on the hub before it has run on a worker.

Its growth stays open. A cure must not cut connections, for example the planned restart of the machine.

## Sudoers proposal
Only the line of `fleet-health-plan-2026-12-23.md` (`fseventsd`, `mds_stores`).

## Also seen
Hub load average 92 (62 % system) at 06:56.

# PDF release retry at 07:05 UTC

Rel43 reached the real 1,792 MiB parent request. Its host refusal reported 756 MiB reachable above the 3,276 MiB floor for 181 seconds. Cargo did not start, and there is no Rel43 capture or site. Builder `20261228T064136726Z-68361-6pv5y9` and watcher `20261228T064136726Z-68360-jzkptp` both ended with failure. The watcher identified that exact terminal run and launched no browser jobs.

Rel44 is the sole fresh release retry. Builder `20261228T070426701Z-43961-395cub` and watcher `20261228T070426701Z-43960-8nutrw` keep the existing 1,792 MiB normal admission and seal procedures. At first read it was still before submission. The native PDF check `20261228T054446320Z-71412-vhnnuy` remains queued, with no compile phases observed. The existing deploy checkout was not updated.

A signed current-source fleet read showed g1-m06 briefly idle with 1,621 MiB, and the admitted read-only doctor dispatch reached its pinned remote execution queue but timed out there (`20261228T070505020Z-48973-cl3wr5`). It did not run remotely. The earlier g1-server readiness and g1-m14 registration failures remain. A separate repo source promotion is active, so re-check installed diagnostics after it completes rather than manually overriding the runtime.

Disk has 20.54 GB free above the 14.50 GB hard threshold but below the soft watermark. The repo-managed unreferenced CAS dry run scanned 15,221 entries and found zero reclaimable bytes (`20261228T070524798Z-51012-arcmjp`). It made no cleanup changes. The disk condition is not the release refusal.

The latest ordinary attachment reopen evidence remains relevant to the rel44 files group. Substitute rel44, out44 and r44 in [the exact candidate commands](REL43-ATTACHMENT-HANDOFF-AUDIT.md) only after the actual rel44 capture and site seal exist.

## Progress at 07:40 UTC

The exact Rel44 bootstrap cleared at about 07:38:55. At `20261228T073933857Z-43822-48r8c6` the real 1,792 MiB parent request had waited 38 seconds and was still queued. No compiler starts, Cargo capture, site, seal or Pages handoff existed. The sibling local native check remained queued at 1,281 MiB. The exact browser watcher remained attached to Rel44.

A fresh signed load snapshot briefly showed g1-m06 idle with 1,520 MiB reachable. The separate named fleet Cargo check went through cut, content session, preparation and upload, then the scheduler refused the worker for live headroom before execution at `20261228T074029613Z-49304-1z7f6o` (exit 2). The native check was not duplicated locally and no production output was changed.

At 07:51 UTC the local native check began compiling under its 1,281 MiB grant. Rel44 remained in parent admission with no release compiler start, capture, site, seal or Pages handoff. The m16 fleet candidate was refused for cooldown before execution (`20261228T074713768Z-89410-06e4ps`). The signed diagnostic now reports validated claimability, reason codes and cooldown scopes; it observed an m16 worker-wide queue-order cooldown and m06 without headroom at `20261228T074823366Z-96934-pjwvs0`. No scheduler policy changed. The 22 release lifecycle regressions passed `20261228T074955525Z-6677-7t4w38` and 34 acceptance-plan/evidence regressions passed `20261228T075020572Z-9429-adif8w`.

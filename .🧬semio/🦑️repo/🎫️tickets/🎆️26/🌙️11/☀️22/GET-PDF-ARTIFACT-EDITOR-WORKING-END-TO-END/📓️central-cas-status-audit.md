# Central CAS Status Audit

The R31 refresh at `1796401260130` reported the same effective 10,641,746,165 free and reserve bytes. It also exposed 36,592,893,952 owned-volume free bytes and 64,748,007,424 backing free bytes against a 79,573,006,745 backing reserve. A fresh signed `g1-server` content-store dry run (`34ded22a1b53`) ended after 120.2 seconds with `Cache host CAS collector is busy`, 0 candidate bytes, and observed lock role `guard-sweep`, PID 98633, heartbeat age 41,158 ms. This indicates observed collector ownership and gives no authorized collection plan. No files were removed.

A signed read-only first-party `remoteCacheFetchV1` request to the resolved cache server full `GET /status` returned `casCapacity` sampledAtMs 1796393147460, freeBytes 10641746165, reserveBytes 10641746165; remote-cache store bytes 90171728, maximumBytes 2576875520 and reservedBytes 0. No collector or progress fields were returned. At that sample free bytes equaled the measured reserve; store byte count is a separate cache ledger, not total CAS usage.

The full status contract and partition sample are implemented in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts:48` and lines 183–192 and 371–372. Fleet status reads a deliberately compact signed projection in `🌐️remote-execution/🚢️status/🟦️.ts:23` and 56–66; local CAS status does not establish server capacity. The cache-host collector maps a locked collector to busy in `🧺️fleet-collect/🔌️real/🟦️.ts:133–148`; this is not a progress receipt. No collection, job or Cargo command was started.

## Refresh

Signed full central status sampled at 1796399589229 again reported freeBytes 10641746165 and reserveBytes 10641746165, with remote-cache ledger bytes 295296111, maximumBytes 2576875520 and reservedBytes 0. No collector progress field was returned. The sample does not establish capacity above reserve for a new upload-dependent remote-only job.

Local read-only `repo cache status --json` reported an empty retired list and partial ledgers, so it did not identify an already-retired largest cache to collect. The largest declared machine store was dependencies at 22163591168 bytes, within quota; this does not establish reclaimability. A recorded undeclared host entry is not proof of safe current collection. Local disk figures do not represent central server storage. No collection or deletion was performed.

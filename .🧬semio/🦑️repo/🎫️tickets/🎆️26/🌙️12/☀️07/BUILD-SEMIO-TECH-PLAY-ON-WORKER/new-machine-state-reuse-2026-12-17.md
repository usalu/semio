# New Machine State Reuse

`SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state` relocates repository cache partitions through `repositoryPartitionBaseDirectoryV1` and `machinePathV1`. The Rustup owner binds its homes to the authenticated tooling-store reservation, rejects unpublished foreign homes, and provisions a missing sealed generation under exclusive lease with online authority. Ambient `RUSTUP_HOME` and manual copying are not supported adoption routes.

Host task CAS uses `SEMIO_CAS_ROOT` when explicitly supplied, otherwise `~/.cache/semio/cas` on macOS, independently of machine state. If HOME and that override are unchanged, the existing task CAS is selected automatically across workspaces. This is source-level selection evidence, not proof of a hit in the active installer. No data or process was changed.

## Unit Cache Donor

The observed identical old and new serde_json local keys were `1c62540fbd6d55a36cbb37d303e944d940f7d57a05e839880f3de5b01f114344` and `b62b53fb53cecb4d110c02e39ef49240f879980f0383e15643df1c788feeac60`. The old root had 3,144 queued uploads including both. Spool jobs contain no endpoint or instance; endpoint, generation and token-hash identify the worker and retry deferral, and takeover changes worker identity. An authenticated importer with independently verified bytes would need its own supported custody; running the current uploader is instead a mutation of the old queue and can also adopt divergent remote results.

The existing uploader bounds work to eight units and three blob uploads per unit, at most 1 GiB in-flight text and 1.25 GiB per entry; it checks for present blobs before transfer. These are resource bounds, not evidence that the full queue is inexpensive or suitable to run during the release. The detailed source audit is in `unit-cache-loopback-donor-2026-12-17.md`. No listener, uploader, cache copy or compiler was started.

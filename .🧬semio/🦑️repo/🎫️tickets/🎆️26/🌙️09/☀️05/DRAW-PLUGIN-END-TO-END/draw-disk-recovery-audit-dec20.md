# Disk Recovery Audit

The isolated dependency provisioning reported 27,890 MiB required and 27,511 MiB free. A read-only `repo cache gc --dry-run --reclaim=1GiB` reported 944.4 MiB potentially reclaimable across 3,468 entries, with 1,420 live-holder entries protected. The Cargo owner separately identified idle lane `q323944` as an 809 MiB candidate unused for one hour; this lane belonged to an earlier failed emitter run. The verified Draw guest stage was not identified as a candidate.

The cache ledger also listed larger undeclared native paths, but their recorded sizes and age alone do not prove they are safe to remove. The dry-run identified no reclaimable obsolete code snapshots or replica-lost data. No files were removed by this audit. Actual GC must re-evaluate live leases and free space, particularly while the independent clean runs.

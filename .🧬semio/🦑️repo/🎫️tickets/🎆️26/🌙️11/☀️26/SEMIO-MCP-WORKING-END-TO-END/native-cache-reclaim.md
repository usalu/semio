# Native Cache Reclaim

`repo cache gc --dry-run --reclaim=4GiB --json --language=en` reported no removable compiler lanes: pf99e3 was in use or locked, 172 hashes kept. The remaining area plan was cancelled after 100 seconds at source.served, to avoid competing with active work. No deletion was performed. The collector protects leased and recently used units, and Cargo-owned areas are reported rather than removed. A corresponding non-dry run should only be considered after reviewing its plan and verifying it targets the host volume.

The shared Cargo pool already selects the newest free lane for the same workspace and crate set, then an eligible same-workspace lane; it waits for a live twin instead of copying it. The current command omits `--fresh-lane` and therefore already requests supported reuse.

The host volume had 23 GiB free; the separate Rust image showed 10 GiB free. A read-only count of completed, failed, abandoned, and cancelled run output logs found approximately 1.19 GiB total, an upper bound rather than approved reclaim: current evidence and quiet-time rules apply. Active logs were excluded. The candidate must free host blocks; removing files within a mounted image need not return host capacity.

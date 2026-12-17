# Current storage headroom

At this read the host filesystem reported 8.4 GiB available; the canonical JavaScript and Play products partitions are absent, while Rust and tools image backings exist and are active. The external `/Volumes/semio-store` reports 108 GiB on its NFS server, but the prior scoped external dependency restore failed with disk I/O, and no supported split backing route has been demonstrated. Its advertised capacity is not local free space.

The latest documented dry runs are historical rather than current guarantees: `20261217T055849184Z-68007-hqmrl6` found about 5.53 MiB ordinary candidates, 14.4 MiB in the inspected protected group and 8.96 MiB of footprint logs, while 807 entries were protected. CAS owner dry run `20261217T072827813Z-83119-rn3gbj` found 82,553,983 candidate bytes and 819 protected units; unreferenced-only `20261217T072722684Z-82028-8dm04s` found zero. The apparent 33.83 GB CAS path sum double-counted hard links. No current large inactive owner-approved candidate is established by these observations.

The earlier scoped JavaScript image admission required 32.1 GiB when 18.5 GiB was free. Current admission must recalculate its own floor; even the historical requirement exceeds today's observed free space by roughly 23.7 GiB. No scan, removal, mount change or collection was launched in this audit.

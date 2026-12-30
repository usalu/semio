# Compiler image small reclamation check

The owner-managed cargo-unit-hashes dry plan on /Users/ueli/.l/3f08/x/p-16c1dec9/m/u, with a 40 MiB reclaim target, returned bytes=0. Lanes p545de2 and p547e14 were in use or locked. No stale unit hashes, idle incremental sets, component runs or ticket targets were eligible. It reported 4.3 GiB rounded free. No collection or lease mutation was performed.

At 06:32:53 UTC statfs on the exact mounted compiler image reported 4570103808 bytes available, 4.25624 GiB, about 6.39 MiB over 4.25 GiB (20261228T063253192Z-57282-7fvmcr). The standard cache collector explicitly preserves pressure-pinned entries; no eligible image candidate was identified. General tools and graph cache partitions are separate and do not establish free space inside this image.

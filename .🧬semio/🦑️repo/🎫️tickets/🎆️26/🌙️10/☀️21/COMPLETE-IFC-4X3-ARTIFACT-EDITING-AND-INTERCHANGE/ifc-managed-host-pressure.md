# Managed build host pressure

The host sample at 03:13 UTC reported approximately 14.37 GB free, hard disk pressure, 4.64 GB of available memory and negative admission headroom. The managed cache ledger is below the host free-space reserve. It reports owned sparse images and separate loose cache entries. Image allocation sizes and ledger eviction estimates do not establish physically reclaimable space on this volume.

The supported `repo cache gc --dry-run --reclaim=3GiB --within=8 --language=en` finished in `20261228T031419195Z-37808-gl8edd`. It found no stale Cargo compiler files or ticket target directories in its bounded early checks. The duplicate estimate `20261228T031523172Z-39857-uoushj` waited for maintenance capacity while the host reported a crowded swap and 2.76 GB available. It was cancelled after admission, releasing the owned leases. No production source, mounted image, Cargo cache or retained graph input was manually removed.

The exact r95 checkout remains runnable and independently verified. Additional browser loads should be serialized. Retry supported cache maintenance when the host can admit it and preserve the active managed descriptor and its retained source inputs.

At 03:39 UTC the host had 18.62 GB free with hard disk policy still in effect. Six obsolete build directories owned by this ticket returned 37,337,380 bytes (`20261228T032258250Z-51272-b5hxkm`). The r95 Pages build, r94 rollback, retained second-engine proof, independent oracles and active source evidence were retained. The pending r96-only checks were retired in favor of one queued door/window acceptance runner. The explicitly reserved 512 MB retry `20261228T032850834Z-60074-693ill` never reached a compiler result and was cancelled.

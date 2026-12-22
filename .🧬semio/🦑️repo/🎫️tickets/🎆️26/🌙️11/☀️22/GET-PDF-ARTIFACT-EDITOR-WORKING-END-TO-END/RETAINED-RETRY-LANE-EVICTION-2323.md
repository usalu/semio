# Retained descriptor lane eviction after admission retry

The real retained playground log lines 5044 and 10813 explicitly say the compiler image removed the idle lane q037f48 after each native admission tempfail and immediately before the same ID was reacquired. Lines 410, 5049 and 10818 record the working lane's 2.1 GiB growth reservation. The allocator protects held lanes.

Run 20261220T232242178Z-82076-sqho3j matched all 601 Cargo artifact descriptors across the two rounds by package ID, target, features, profile and exact output filenames. Cargo marked every artifact fresh=false. The second round reported 126 local unit restores and 475 compilations. The lane was physically removed despite matching output names. Exact shared-store absent keys and two verified earlier shared evictions were a separate fallback loss reported in RETAINED-RETRY-UNIT-CACHE-2214.md.

Bounded lookup join 20261220T232146770Z-78535-g0a2c7 found 266 sampled second-round misses with extern components as the only changed named match evidence. Rotation and duplicate slots limit coverage. The descriptor library's same slot changed keys from bb6f4370ddc5 to 769bc03d3dfa with thirteen changed direct extern components. Its toolchain, source, platform, roots and environment hints matched. Both final executable attempts were deferred before rustc ran.

Keeping the funded product lane could retain the working Cargo fingerprints across typed retries while Cargo, recipe and unit locks are settled. It cannot provide missing memory. The third attempt proceeds unchanged. No process, thresholds or compiler inputs were mutated by this audit.

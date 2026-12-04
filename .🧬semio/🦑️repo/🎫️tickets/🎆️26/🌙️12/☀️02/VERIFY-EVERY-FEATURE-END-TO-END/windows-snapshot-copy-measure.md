# Windows Snapshot Copy Cost

The managed native WGPU command recorded SHA-256 50e7eada5ece for 178,990 source files after 6,750.32 seconds and entered the one-target graph plan. This elapsed time includes two physically separate tree clones. A fresh copy cannot be skipped merely by assuming the two lanes have interchangeable ownership.

A C: probe used a balanced 1,152-file synthetic source under the ticket. The existing production landCloneTreeV1 fallback took 7,591 ms and 4,710 ms. A comparison capped at four disjoint subtree copies took 2,578 ms and 2,313 ms. The test alternated in production, comparison, comparison, production order. It verified every relative output filename and its SHA-256 for all four copies. The slower and faster samples show appreciable background activity. These values do not predict the full checkout or establish linked paths, modes, cancellation, or correctness on a real snapshot.

A separate focused track is checking a Windows-only bounded path that retains the library copy semantics per subtree. Its physical Windows coverage must include junction and symlink behavior, refusal and cancellation cleanup, and a return only after writers have drained. Other platforms keep their existing reflink and copy paths.

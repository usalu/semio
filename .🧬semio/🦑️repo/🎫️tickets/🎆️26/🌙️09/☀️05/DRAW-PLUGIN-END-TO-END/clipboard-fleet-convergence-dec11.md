# Clipboard Fleet Convergence

The bounded journal tail after the previous captured heads reached all newly captured heads with zero matching events across 64 scoped entries: the three paid-work paths, clipboard paths and the available native coordinator candidate paths. This does not claim coverage of all 128 Draw paths. A separate exact clipboard scan from snapshot `1796959125401-000129-g1-server` through captured heads found no clipboard-path events.

The snapshot encoder and decoder bodies equal live. The proposed raster-match source is absent in both. The snapshot clipboard job, unit test and fixture differ from live: respectively `2fd1ac1f` versus `eb5992be`, `231e6eee` versus `84522eaa`, and `647f90f6` versus `baf307ad`. These are pre-existing snapshot differences, not newly observed post-cut changes. The coordinator fixture blob was verified by SHA-256 and lacks `rasterPacket` and `rasterCases`; the live fixture includes the packet and five raster cases required by the staged compact-roundtrip candidate. Preserve the live fixture additions when reconciling.

The journal results are bounded by the recorded heads; concurrent later writes remain possible. No source was edited.

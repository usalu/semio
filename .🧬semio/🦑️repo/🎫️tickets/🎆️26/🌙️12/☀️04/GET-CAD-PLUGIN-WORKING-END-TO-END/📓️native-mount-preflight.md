# Native mount capacity preflight

At 21:09–21:10 UTC the limiting fixed image `/Users/ueli/.l/3f08/x/p-16c1dec9/m` reported 11,776 MiB total and 5,275 MiB available. The previously observed component pass required 6,640 MiB and saw 5,353 MiB. The live MCP process 81011 held this image and the exact `qf3ff80` Cargo custody and target leases; its recorded lane size was 5,258,247,978 bytes. The separate CAD `p51e74d` lane recorded 12,902,693 bytes and a future hold.

`repo cache gc --dry-run --reclaim=2GiB` initially reported zero eligible stale Cargo lane/hash or incremental sets. The broader read-only scan was cancelled before completion to avoid competing with active work; it therefore establishes no complete GC inventory. The cache GC help says owner-managed Cargo areas are reported rather than removed by ordinary collection. No independently owned sufficient candidate was identified. No content was removed.

The gate calculates needed bytes as prediction plus reserve and subtracts remaining running-pass charges from headroom; these observations do not prove a sibling-descriptor double count. The actionable path is to let the active MCP build finish and release its exact custody lease, then retry the supported admission/reclaim path with fresh measurements. Finishing the build does not itself guarantee that the repository GC will collect its lane or create enough free space.

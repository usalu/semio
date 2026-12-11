# Graph Registry Follow Missing Snapshot Refresh

The energy publisher could not load registry-follow because its new snapshot-refresh import referenced a missing module. The live tree, local replica conflict records and retained files, and six newest shared origin snapshots contained no matching implementation. The SHA-256 verified retained registry-follow blob `55c1c4fcfe08a88f71641d3756ec84f7758962e7d395a1f542c44c065fcb35f7` supplied the preceding cohesive implementation. Removed only the unavailable import and its dependent refresh branch; preserved the newer typed owner-manifest refusal handling. This restores the prior snapshot behavior: missing files are not dynamically copied from the live tree.

A focused static check found all 10 relative imports present (run `20261211T041018152Z-23491-6sz8hm`). A direct Bun import was also started separately. No native build was started.

# Paid-work coordinator comparison

The held tree and live tree matched on all three guarded files when checked. The captured coordinator journal reached its recorded heads, with the following latest matching SHA-256 bodies:

| File | Live and held | Coordinator |
| --- | --- | --- |
| retained-turn | `d32ab88962c7291c21449129dadb62295feec828c3391eef1d2d4a28b5de399b` | same |
| shard-client wire | `db4dd981eee5b227f74984b545742b016d58ff7e4c2a7669a09f19e74f8e2367` | same |
| handle-turn-drive | `08b7ec76e2970fda811d081b37ca362479851dbedd03fee2ff4bc23c55e01cfa` | `8ba1b8a51f2e633fabe4673dba6e9e72bd13bed3fd569649ab3eaa29844b4813` |

The distinct coordinator body is verified and preserved in `🗑️generated/performance-dec10/paid-wake-peer-snapshot-dec11.zip`. The live body has additional scoped blob reads and blob-write effect-owner handling absent in that coordinator body; preserve these when applying the guard. This comparison is bounded by the captured journal heads and does not guarantee no later concurrent writes.

The retained-turn job-funds test fixture defaults `workUnitsSpent` to `1n`; exact done-result assertions at lines 38, 55, 68, 134, 147, 172, 212, and 279 may require the new result field where applicable. No tests were run.

## Job-Funds Test Scope

The held tree, live tree and coordinator snapshot all have SHA-256 `fab4864cde0c635bc21e480b6879dc20229bc37e74c328679b9fcfad6cb72e62`. The post-cut journal scan reached captured heads; its only exact-path event, `1796961843599-000090-g1-server`, repeats that same body. Re-read before any edit because later fleet writes remain possible.

# ZIU Point Scan and Material Review

Read-only review of inventory e2e11d6cb12bc5882597214142533cf0cdda4323b5a135a3bbf266e8fef45880; no build. The bounded scan is used by OriginalIfcWriterStart receive_point_once_step, including roof point, axis and mesh-axis receivers. Its 352-byte coefficient cap matches Part21F64Decimal MAX_COEFFICIENT_BYTES, and the active scan is owned in the retire-derived writer.

Ifc append_point_once_step still uses the atomic existing_point_step, and horizontal writer line 759 calls it. The bounded claim must therefore not cover all original point paths. Route that owner through a retained source-bound point receiver or give append its own cursor, preserving the warm shared-cache behavior. The swept material upper path borrows its shape in scope and does not spend a retained item before writer progress; no one-item deadlock was found there in source inspection.

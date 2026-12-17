# Raster Admission Capacity Audit

At the 17:52 capacity sample the binding was memory budget: host available 7635 MB, floor 3276 MB, unrealized reservations 3110 MB, unmanaged budget 4096 MB, and headroom −1371 MB. Standard retry PID 28591 requested 2688 MB; GPU test PID 88029 requested 2351 MB. The reported live blockers were graph-plan PID 1663 at 4257 MB reserved, MCP staging PID 81020 at 1346 MB, and the MCP service at 1070 MB observed. A GC process held 764 MB. These are shared active processes, not identified abandoned Raster work.

The disk controller independently remained at hard recovery, with 16.15 GB host free and host GC/dedupe running toward its 31.7 GB target; the Rust image reported 16.15 GB free. No obsolete Raster-owned process or artifact was identified whose scoped removal has a measured benefit to the memory binding. No deletion, signal or build was performed.

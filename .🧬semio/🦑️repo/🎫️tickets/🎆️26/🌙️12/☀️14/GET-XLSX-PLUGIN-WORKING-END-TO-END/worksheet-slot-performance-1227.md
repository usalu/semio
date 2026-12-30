# Worksheet slot allocation

Worksheet creation now indexes the existing sheet IDs and part paths once before selecting an unused ID and package path. Part paths in the authoritative worksheet XML inventory and the opaque OPC inventory both count. Each namespace retains its existing allocation order, with the first free ordinal selected independently for the sheet ID and for the part path.

The optimized native probe matched six language-neutral cases. The previous scan took 18.431 ms for the 4,096-sheet dense case, and the current allocator took 0.581 ms in the final run. The measurement covers identity and path selection only. An independent SQLite search matched the fixtures, including a 4,096-sheet archive authored by XlsxWriter and read with lxml. A separate integrated mutation law checks that a reserved opaque OPC part survives worksheet insertion. That law was submitted through the repository runner and remains pending.

[Native slot probe](./worksheet-slot-native.py) · [SQLite and XLSX oracle](./worksheet-slot-oracle.py)

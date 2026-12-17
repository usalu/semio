# Resident Service Capacity Relief

`HostCapacityHandleV1.serve()` is an owner-held lifecycle operation: it marks the service as serving, after which `servingHostMegabytesV1` charges measured use with the configured margin; `rebuild()` reacquires the reservation before a rebuild. The idle policy can also reduce the accounting of sufficiently low-use grants after its configured observation window. Both paths preserve the running service.

The observed four interactive MCP service grants each reserved 1024 MB and held 178–186 MB, but the capacity status exposed neither a low-use timestamp nor a serving timestamp and reported no idle grants. No supported external CLI or MCP operation to mark another process’s grant serving or yield it was found. Mutating grant files or terminating these live services would bypass ownership and was not attempted.

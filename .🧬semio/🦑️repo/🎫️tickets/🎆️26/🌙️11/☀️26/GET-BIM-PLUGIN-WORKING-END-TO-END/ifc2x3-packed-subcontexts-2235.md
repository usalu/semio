# Packed subcontext cells

Private delta `ifc2x3-packed-subcontexts-2235-delta` has manifest `cae64282957b2cd9c697dcdf2c8bb6eae6d0a390d4f5c8f1d091300a0e950674`, postimage `0676e5504f13362cbbcd765a0ed7458ee5df1feb918e78a4be1bd0b425953976`, and 2235 preimage `d68893de4bddd04a590f9a2f847db4e03dcb3829c3c9ea13f5f8726ff69e6b62`. Hashes, bound read, ordinal, graph append, funded list access and close anchors verified; rustfmt passes. No compiled or runtime checks.

Three subcontext cells share one list, with length locked to the authored output ordinal. Each source-kind keeps copied numeric parent and slot only; owned donors do not borrow one another, and graph output continues in authored order. Controlled list retirement is reverse order, unlike the former per-cell forward path. No page or donor address is retained across turns. The inherited unit cancellation fixture still exercises the same full writer close but does not specifically inject cancellation within this cohort.

Two inline PagedList headers are removed; the source fields amount to at least 128 bytes on this host, not a measured total struct-size improvement. Exact 4096-byte grant, page allocation and cancellation tests remain outstanding, and other inline families still prevent claiming completion.

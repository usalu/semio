# Hub Capacity Snapshot

At 01:08 UTC the capacity report showed 7,258 MB available, a 3,276 MB floor, 142 MB spare after the 3,840 MB React reservation (its observed value was unavailable), and the older Hub request for 4,096 MB. Crediting that entire React reservation without changing any other number yields 3,982 MB, 114 MB short, but process exit will also change actual available memory and other grants. One sample therefore does not prove a persistent post-React head-of-line stall.

A 3,584 MB initial request is 398 MB below that single-sample projected ceiling, not a guarantee of admission or sufficient compiler budget. Earlier release Hub logs show individual broker growth from 768 MB to approximately 1,037–1,093 MB, but they do not prove every later unit fits a 3,584 MB enclosing grant. Growth requires actual admission and enclosing allowance. No queued request or process was changed.


## Active React Reservation Measurement

At 01:15 UTC the live React grant still declared 3,840 MB reserved and a null observation. A process-tree census recognized its 15 processes and summed 1,247.7 MiB RSS. A later three-sample probe of the same owner used the macOS pressure-accounted footprint ABI that the repository uses. It saw 16 processes and 4,261.1 MiB on each pass, with no missing measurements and sub-millisecond traversal. RSS and footprint measure different quantities. The physical result provides no evidence that simply lowering the active React grant or bypassing the ledger would safely admit other work. Current source deliberately preserves nominal coverage for retained grants, validates owner identity before publishing measurements and rejects overlapping credits. The current null ledger observation has no established root cause, and no policy or grant was changed.

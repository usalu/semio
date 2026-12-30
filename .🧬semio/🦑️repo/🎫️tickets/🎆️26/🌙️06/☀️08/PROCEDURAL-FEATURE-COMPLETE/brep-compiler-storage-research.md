# BRep compiler storage research

The BRep owner refused prototype-03-lean at 5837 MiB required versus 5129 MiB free, with the 2048 MiB reserve included. It already tried stale ended component runs and idle incremental cleanup, then reported the fixed 11776 MiB funded child cannot be grown in place.

At 04:51, repo cache gc --area=unit-cache --reclaim=1GiB --dry-run scanned /Users/ueli/.l/3f08/x/p-16c1dec9/m: zero idle incremental sets and zero bytes available. It identified idle p63c320 at 0 MiB and p19d746 and p698e9d as held or locked. No eligible reclaim of the required 708 MiB was established. Math was starting and the image was not idle.

The compiler owner supports explicit SEMIO_COMPILER_CHILD_REBIRTH=opportunistic on a compiler-lane command, or waiting to queue for exclusive custody. It only acts if the committed child is below the current policy quote and retires the child including its published binaries before funding a new child; no holder is stopped. The read-only owner geometry query at 04:52 returned quoted filesystem 17072914432 bytes against committed 12348030976 bytes. This is conditional on funding and complete custody and must not run while the image or its required products are held. The fcd snapshot is outside the compiler child, but this does not establish safety of retiring other products. No resize, collection, build or source change was performed.

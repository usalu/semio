# Disk reclaim audit

The host disk monitor entered its soft threshold while Play was planning. The read-only GC trial `20261213T023547290Z-73241-qn3lhl` reported about 1.77 GB in candidate removals and separate proposed rotations of the Rust and Products images. The images remained mounted and the release continued. This trial performed no collection.

The largest candidate printed as `stray:Users/ueli/Documents/semio/.cache` with entry `b`. This is a relative path under the checkout. Its absolute destination is `/Users/ueli/Documents/semio/Users/ueli/Documents/semio/.cache/b`. It differs from the active build-image directory at `/Users/ueli/Documents/semio/.cache/b`. The stray contains one old dependency relink staging tree. The active root dependency link resolves to its separate declared dependency image, and a read-only Git index and lease query showed no tracked file or listed holder for the stray stage. Those checks do not prove all operating-system processes have closed it.

The collector validates `--area` against declared IDs and the aggregate `retired` and `undeclared` categories, so it cannot select this one stray. The aggregate plan also reports image maintenance and can invoke tool verification. Neither the aggregate collection nor any manual deletion or image rotation was started.

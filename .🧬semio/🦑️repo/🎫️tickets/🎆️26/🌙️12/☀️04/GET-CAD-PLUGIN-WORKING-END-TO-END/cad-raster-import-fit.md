# Native raster import fit

The native raster import retains its previous square-root scale and integral truncation. After assigning a minimum of one pixel to each side, it also clamps the larger side to the integer pixel budget divided by the smaller side. The longer side is clipped only if the existing fitted result exceeds the budget. This keeps both orientations of a 4,294,967,295-by-1 image within the native 4,194,304-pixel limit.

The existing native regression referenced a missing fixture. It now consumes the fixed-budget rows from the shared renderer `fitted-picture.json`, verifies actual area against the limit, and retains English and German size-notice checks when an image is scaled. The native source SHA-256 is `362d8e7918b2db372f2a479fdce52583366384a88b49cbe69df7fbb8379ec155`. The test SHA-256 is `f21d9be3786605b828e2279b38f494d2c2b8e81b2dd15f526e0a017c33b62701`.

The live browser helper passed all seven shared fixture cases in `20261228T031022366Z-67442-bk94rh`. An independent Python Decimal oracle reproduced all seven expected sizes in `20261228T031033518Z-68008-1qsojt`. The isolated rustc attempt streamed the actual native function and fixed-budget fixture into a single-file test without opening the workspace. Its repository governor asked for a 3,584 MB Cargo grant. The test stopped at the 25-second caller limit before the compiler started in `20261228T030420676Z-51611-qkpozk`. Native execution remains pending, and no additional Rust build was queued.

The native regression is `an_oversized_import_keeps_its_shape_within_the_fit_extent` in package `semio-s-artifact-raster-raster-import-ingress`.

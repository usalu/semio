# Indexed selection of frames across pages

Selection commands now build a set of selected IDs and visit each frame once. The result retains document page order and frame paint order. Duplicate selection IDs and IDs no longer present in the document do not introduce duplicates or new output.

Three neutral cases check multiple pages, repeated IDs and empty or stale selections. SQLite independently derives their order. A fourth stress case selects all 192 frames in reverse order.

- Red `20261228T102322126Z-33223-iagp9a` read 18,528 frame IDs in the stress case.
- Green `20261228T102409603Z-35001-k1ubzq` passed all four cases and read 192 frame IDs.
- The scoped diff check passed in `20261228T102409510Z-35002-4bd456`.

The mounted selection suite remains pending. The active Pages proof predates this live source change.

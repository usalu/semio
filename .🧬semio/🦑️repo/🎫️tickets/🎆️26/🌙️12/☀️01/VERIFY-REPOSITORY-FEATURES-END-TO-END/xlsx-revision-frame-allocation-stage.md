# Fallible revision frame pages

The staged revision worker allocates each admitted page through the system allocator and records three distinct outcomes. Denied admission has no allocator marker. A refused attempt records zero retained bytes. Successful allocation records the exact native page layout size. The worker seals traversal on refusal and retires earlier pages before returning the original snapshot and path.

The focused harness injected a real allocator failure on the second page of an original nested XML tree. The first page was retained, the failed request added no bytes and the first page was fully released before the worker returned. The returned source and path were the original allocations. Eight focused Rust tests and eight independent XML address cases passed. The test also covers denied allocation with no marker and successful page growth and cancellation.

This is a local allocator receipt. The framework must still lend and settle the original effect marker, account for frame and cursor updates, and drive this behavior through the real Store-issued work and close path. The current native and browser runs do not include the staged allocator.

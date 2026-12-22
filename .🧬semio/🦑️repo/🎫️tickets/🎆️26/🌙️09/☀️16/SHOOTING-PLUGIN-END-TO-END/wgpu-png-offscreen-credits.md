# WGPU PNG offscreen credits

PNG export previously requested the full screen compositor allowance. Each input reserved at least 6,144 of the shared 16,383 pages, so the adjacent last presented frame, next screen frame, and PNG export could exceed capacity with no draw bytes at all. The export can retain its packet during asynchronous device creation, readback and encode.

The PNG path now reserves an offscreen scene allowance of 16 MiB for upload bytes and 256 command pages. The shared ledger reserves both allowances and retained draw bytes. Upload measurement enforces the byte limit, and the command page allocator checks the reserved page count before allocation. The two-screen baseline plus offscreen baseline leaves 2,815 pages for other measured allocations. The default screen allowance remains 32 MiB and 4,096 command pages.

A source and arithmetic check passed with the independent JavaScript fixture. A native regression checks the actual ledger delta, page allocator boundary, upload limit, and retirement. Native and browser execution still need verification on the refreshed source cut.

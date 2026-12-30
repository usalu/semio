# Captured document incarnation on live source

The WASIP2 errors in cut `64a6552eba3b` name a missing `CapturedDocumentIncarnation` and missing permit member. Both are present in live source: the view operation-context owner defines the copyable opaque `u64` capture and exports it through the declaration view root; the reserved permit stores that exact non-optional type and requires it at construction.

Original lease admission records the actual child-composition incarnation at operation reservation and transfers it into the capture; both framework permit constructors consume that same value. The retained emission frontier compares the captured value to the permit before mounting. A source scan found two permit constructor calls and no other permit literals in OS modules. The mounted operation itself is separately owned by another worker.

No source edits or compiler execution were performed. The live type, export, permit, and producer source hashes are respectively `c1efb5d889c2f38093f51b0e85deee85f314385eda624e53cc95e662157bfc90`, `4498075da4277d2f4abd27c5bddd381701b29df3c526d321fabc538735edb3a8`, `2d0403bc9a410fafb7a5ec17131e12316d2a6596253eef23996a54c7ca1fbb8a`, and `db959de339ccf417ef61a00795c2163166a2b53487c3a293b0f6dd3fedcdf05e`.

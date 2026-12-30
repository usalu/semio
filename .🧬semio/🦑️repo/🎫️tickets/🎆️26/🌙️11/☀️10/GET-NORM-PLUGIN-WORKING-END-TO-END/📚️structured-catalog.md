# Structured catalog assembly

The catalog reserves `total * size_of::<SharedUtf8>()` bytes for its contiguous output, using checked arithmetic and the caller’s original construction admission. `total` is an upper bound; omitted oversized entries need not fill it. The original input remains in its slot until admission succeeds. Each accepted string enters `SharedUtf8::receive_original` under the actual original effect, and is appended in a separate paid turn. The catalog retains partial entries for paid retirement on cancellation. Finish also funds an empty catalog when there are no entries.

The enclosing source and allocator receipt tests are owned by the integration work. This helper has not been compiled or independently tested in isolation; its parent module is being authored concurrently.

## Structured writer

The writer binds the original caller and decoder, initializes a bounded JSON cursor lazily, and preserves its encode continuation and output through paid retirement. Each advance borrows the same caller-owned source and settles one measured cursor step. The caller must keep the source stable until completion. Integration compilation, cancellation, and allocator receipt tests remain outstanding.

Measurement-only advancement stops at the settled cursor measurement before output allocation, permitting selection against the declared output policy. The same stable source can subsequently be written normally or the cursor can be retired. Integration tests and compilation remain outstanding.

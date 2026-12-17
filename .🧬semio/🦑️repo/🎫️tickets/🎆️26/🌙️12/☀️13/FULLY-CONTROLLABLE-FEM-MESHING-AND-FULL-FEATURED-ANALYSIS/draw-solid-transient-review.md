# 3D Solid Draft Transient Review

The draft snapshot codec now passes `(bytes, spec, options)` to the Store pack decoder and implements the noncontiguous byte-source decode path, including the same exact envelope check. The draft's bounded transfer preflight inspects at most 85 closed rings, rejects incomplete closed rings and over 256 total points, and quotes actual vector capacities with checked arithmetic before Store enforces its byte limit.

Added source regressions for text and binary round trips of a nested open/closed draft, the byte-source path and truncated input, replacement/inverse semantics, and transfer preflight limits. Rustfmt parsed the edited source. These tests have not been compiled or run: the integrated build is blocked earlier at instance dispatch and the native shared caches are in use. The parent module's prior `retained_bytes` helper is unused after this change.

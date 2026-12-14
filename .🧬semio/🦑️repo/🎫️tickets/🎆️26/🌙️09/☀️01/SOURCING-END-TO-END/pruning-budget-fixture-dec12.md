# Cargo pruning budget fixture repair — 2026-12-12

The neutral actual-maintenance fixture supplied the former assertNativeCacheDescriptorCustodyV1 port after the owner changed to assertNativeCompilerDescriptorOrDeferV1. The extraction harness returned a falsey absent-port result, so the real owner followed its deferred result branch and the fixture incorrectly expected an object. This was fixture drift, not an observed production failure.

The fixture now provides the current successful custody port and checks the observed result, exact directories and owner, and strict waiting/no-deferral arguments. The real production implementation is unchanged. The existing JSON schema and independent SQLite selection oracle remain in use. The focused budget suite passed all 12 tests (1,424 assertions), run 20261212T151712499Z-99679-i6yqx0.

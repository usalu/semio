# Draw shares verified download bodies and releases unused cache reads

When the same verified release asset was needed by storage and by callers waiting on the same transfer, each response was constructed from the full byte array. A cache-hit verification also left the body of the returned cache response untouched, even though it only needed to establish that the key existed.

The release transfer now snapshots verified bytes once in an immutable Blob and constructs independent response streams over that snapshot. Each response still carries the verified file's content type. Cache hits release their unused stream even when the caller aborted while waiting for the cache lookup.

- Before the change the shared-reader test observed no immutable snapshot. The two cache cases observed no release of their unused body. Red runs `20261230T043736519Z-75470-0dn074` and `20261230T043824409Z-9589-e4o1nm`.
- Independent Node ran all three cases. One snapshot serves three readers, mutating one reader's extracted bytes leaves the other two exact, and both cache cases release without a fetch or write. The full Bun startup and worker suites passed 178 tests. Runs `20261230T043836994Z-18061-z0nh0v` and `20261230T043836968Z-18060-rvymtd`.
- The Vite-built release fixture passed release identity, digest-pinned promotion, installed-byte verification and connected packaged boot/worker recovery. Run `20261230T043836987Z-18059-vux56k`.
- The tests establish response ownership and stream release. The current native release and Chromium remain queued, so no browser memory or timing improvement has been measured.

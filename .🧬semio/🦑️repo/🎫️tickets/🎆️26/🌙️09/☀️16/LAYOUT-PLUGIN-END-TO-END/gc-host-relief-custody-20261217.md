# GC host-relief custody

`collectRustImageV1`, used by the automatic reclaim and `repo cache gc`, measured the compiler unit root via synthetic `nativeFreeSpaceSyncV1` and named that host free space; it also sized the host floor from the compiler volume. The only production consumer of `hostFreeBytesOfRootV1` was this collector. Neither the directory-backed lane root nor every candidate lane carried proof that reclaiming it would relieve the swap-backing filesystem.

Removed that separate host-relief addition and the now-unused synthetic helper. Destination pressure, explicit demand, quota, native unit collection, incremental and idle lane collection, and compiler/lease custody are unchanged. Existing host warden and the pool's separately identity-checked swap-volume relief own host safety. No claim is made that distinct APFS filesystems sharing a container return blocks to one another.

Changed `unit-cache/🧹️gc/🟦️.ts`, `🧹️gc/♻️auto-reclaim/🟦️.ts` and `🧹️gc/🧪️tests/🧵️host-relief/{🔣️.json,🟦️.ts}`. The obsolete image-host collector integration vector is replaced with neutral destination cases, independent Python answers and real idle lane checks. Host-relief suite passed 6/6. The adjacent auto-reclaim suite passed 8/9: its unrelated native-flow fixture fails schema validation because required `kicks` is missing. No live GC, mount, daemon restart or build was run.

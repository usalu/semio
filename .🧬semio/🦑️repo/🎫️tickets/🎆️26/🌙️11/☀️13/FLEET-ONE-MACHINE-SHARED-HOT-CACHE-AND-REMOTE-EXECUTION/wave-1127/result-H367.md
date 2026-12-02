ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H367/stage (gate check pending (train); no land-order dependency; lands independently)

# H367: a store root on its own volume is budgeted by that volume

Defect: `measureCasPartitionV1` measured the host partition (the .dmg's partition: 926 GiB, 88 GiB free) for a root mounted from cas.dmg (83 GiB volume), so cap, collection start (0.9 x cap), partition watermarks and hard reserve were all derived from the host. The volume filled to 95 % with no collection; writes failed 503/507.

Fix (1 source file, 3 new test files, no second budget):
- `cas/🌡️partition/🟦️.ts`: `measureCasPartitionV1(path, ports)` takes injectable ports (space, owned, role). A root that is mounted from its own image (image file next to it exists, root on another device than its parent) is measured as the volume: totalBytes = volume size, freeBytes = `casOwnedVolumePartitionV1` = min(volume free, host free above the host's own hard reserve + the volume's reserve), i.e. the growth limit of the sparse image never lets the volume grow the host into its reserve. New optional `hostTotalBytes` lets the machine-budget ceiling (hostSharePercent) apply to the host, since nothing else lives on the volume (otherwise 60 % of 83 GiB = 49.75 GiB cap clipped a cache-host below its 54 GiB working set). Unmounted-image roots and plain directories behave as before.
- Cap, reserve, watermarks, enforcement and collector all consume the same CasPartitionV1, so they follow with no further change. Unreferenced-first is already the collector's order (candidates are unreferenced+expired; held entries only on cap shortfall); with the start now computed from the volume it runs at the 0.9 x cap watermark instead of never.
- Tests `cas/🧪️tests/🧊️owned-volume/`: language-agnostic fixture (96 rows: roles x volume 83/200 GiB x volume free x host 926/228 GiB), independent Python oracle (free bytes + reserve), injected-port scenario tests: the incident (71.9 of 83 GiB, 4.3 free: cap < store, decision not allow, old host-based cap > store) and after gc (54 GiB, 29 free: allow, cap between store and volume - reserve).

Proof: `repo land check` all gates passed (limits, typecheck 77 s, suite-law, tests 249 s incl. build-cas tests, volume tests) (log deleted). A first run failed only my two new tests (image path read from FS, 60 % clip); fixed.
Not run: real hdiutil mount (existing volume test needs darwin hdiutil; the new tests use injected ports); live `repo cache cas status` after landing should show total 83 GiB and reserve about 9.96 GiB.
Open: free bytes ignore blocks already allocated inside the image (conservative); sparse image compaction not addressed.

ready to land: /Users/ueli/semio-wave-sp/1203/U2/stage (stage typecheck passed: 145 files, 350 s; 3 errors elsewhere not in the stage)

# U2: 507 on fleet verification, pin pressure

Finding: the live pin (27.23 GiB, 79,649 objects) is within its bound at the current 56.5 GiB cap (share). At the 16.5 GiB cap the floor (40%) plus the "own pins minus nothing" formula kept the server pinning while the partition sat below its 9.91 GiB reserve (4.95 GiB free), so the store stayed above cap and every write was refused until disk freed.

Stage:
1. pin-budget: `pressureBytes` fact + `remoteCachePressureBytesV1` (max of used-above-cap and reserve shortfall). Under pressure the bound is min(bound, own pins - pressure), floor waived, never negative. Schema, Python oracle (320 seeded bounds incl. pressure) and incident tests updated.
2. server `remoteCacheBlobBoundV1` computes the pressure from usage hint, effective cap and partition reserve. Entries beyond the bound are evicted LRU by the existing planBlobBound, their blobs unpinned and swept.
3. store: after a capacity refusal, writes wait up to 8 s (30 s window) for the relief collection (backpressure), then go on; calm stores never wait (new test dir 🌡️pressure-relief).
4. land gate: a 507/insufficient-storage fleet answer is the typed reason `fleet-store-full` (bilingual short notice `remote.store-full`, ran.detail `fleet-store-full`); the gate runs here, never fails.

Measured (fake, 79,649 blobs of 27.23 GiB, cap 16.5 GiB): pin pass 22-700 ms, heap delta ~0 MB; pins 27.23 GiB -> ceiling 8.25 GiB (24,131 objects). Pin set is NOT the heap driver: live pid 76324 footprint 5.7 GB is 5,740 MB "App-Specific Tag 1" (JS heap); a pin set of 80k hashes is a few MB. Retainer not found (no heap snapshot allowed); candidates: upload buffers / refCache / index. Not fixed here.

Proof (overlay /Users/ueli/.l/3f08/boot-U2, load 50-80, nice 10): pin-budget 8 tests incl. Python oracle pass; pressure-relief 2 pass; pin-ceiling pass; land test "full fleet store" pass. Pre-existing: server admission test "a 507 names the bound" fails on live too (3/3, load-dependent), not caused by this stage.

# Native compiler reclaim diagnostic

The repository native CLI routes selected cargo-unit-hashes directly to the Rust unit-hash owner. Its source admits an explicit store and dry-run, without opening the generic products image, and its own lock/liveness inspection protects active profiles and lanes. Exact bounded command:

`repo cache gc --area=cargo-unit-hashes --store=/Users/ueli/.l/3f08/x/p-16c1dec9/m/u --bytes --dry-run --reclaim=3GiB --language=en`

At 14:08 it exited 0 in 0.73 seconds without waiting on the products image. It reported bytes=0, one active compiler lane q1299a9 protected, 1161 units retained, no stale units or temporaries and zero lane or incremental sets planned from two lanes. A dry-run is a point-in-time observation, not held deletion authority, and this native unit collector does not establish what a separate whole-lane image collector would reclaim. Bytes available inside the image are distinct from returned host blocks. No deletion was performed.

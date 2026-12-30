# WFC same-cut capacity retry

`repo capacity run --help` documents a machine-wide reservation, queued under normal admission, with its grant passed in the child environment and released on exit. The root script helper `reserveRootCommandCapacityV1` in the host-capacity owner reuses an inherited grant for the ordinary case; special retained-reservation requests only reuse a qualifying retained grant, and Cargo's separately managed descendant lanes remain subject to their own admission. This is not a guard bypass or a promise of no descendant accounting.

The cancelled run log records managed source root `/Users/ueli/.l/3f08/c/40c52945aa97`, full digest `40c52945aa979e2cec59f9357e984ca4cb12d083648448022de6199ba2bcfbdb`. A read-only filesystem check found that directory still present. `runRepositoryComponentDriverV1` accepts `--snapshot-root` only for a managed checkout directory, holds it and verifies its receipt/digest before use; it refuses a missing or retired snapshot. The documented honest retry shape is:

`SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release repo capacity run --memory=2048 -- repo components describe wfc --profile release --facet browser --snapshot-root /Users/ueli/.l/3f08/c/40c52945aa97`

2048 MB is a reservation above the observed 1464 MB at cancellation, not a measured sufficient peak. The scheduler may wait or refuse; memory growth, compiler lanes, disk admission, source validity, emitter freshness and final output checks remain normal. Confirm the runtime reports the expected digest, actual reservation and terminal result. No build was started by this audit.

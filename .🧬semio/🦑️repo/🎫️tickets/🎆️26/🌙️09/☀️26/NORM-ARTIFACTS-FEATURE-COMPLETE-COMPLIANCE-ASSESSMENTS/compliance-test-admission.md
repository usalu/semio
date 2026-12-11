# Compliance Test Admission

The repository limits check counted 4,088 active lines for the compliance library compiled with host tests, exceeding the 4,000-line admission threshold. The incremental evaluation unit and latency suites shared fixtures under that library test target. They now remain together in a dedicated Cargo integration-test target, using the public compliance API; the tests and latency assertions themselves are unchanged.

After the split, repo limits reports 3,260 active host-test lines and zero over-limit units. The focused native test run is pending the managed source snapshot and compiler admission.

The repository test-file runner could not discover the newly registered target in its captured snapshot and ran zero tests. The repository Cargo ingress refreshed the Norm Cargo.lock, then refused compilation because the installed repo binary has a stale capacity-policy contract; a reinstall is already running. The target therefore remains uncompiled and its tests unverified.

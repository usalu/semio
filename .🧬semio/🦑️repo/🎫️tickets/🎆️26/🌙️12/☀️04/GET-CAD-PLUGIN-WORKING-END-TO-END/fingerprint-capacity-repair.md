# Fingerprint Capacity Repair

The scheduler and capacity command called withCommandFingerprintCapacityV1, but its production owner export was absent. It now obtains the existing retained root reservation for the bounded fingerprint phase, refuses to read on disabled or underfunded admission, propagates cancellation and releases only after the read settles. The scheduler's existing neutral cases and SQLite oracle cover the surrounding flow; new owner tests cover underfunded admission and a cancelled read retaining its grant until settlement. Exact production-source Node VM checks passed for those paths and disabled capacity. The managed Bun tests were not run.

Before dependency installation, budget opening's producer and publication setup imported @semio-tech/process from missing node_modules. They now reference the identical canonical package export source paths, matching the bootstrap owner's existing convention. All four source paths exist and both edited modules parse.

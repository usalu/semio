# Native snapshot directory copy

The macOS snapshot lane now calls the selected Rust repository executable to clone a physical directory. Four bounded workers copy independent subtrees. Each worker uses the system copy-on-write operation for files and symlinks. The owner publishes the complete private staging directory with an exclusive rename. A cancellation waits for the worker process to exit before returning. Unsupported platforms and filesystems use the existing platform copy path.

A comparison against the real build-library subtree of e8bcdda6eb91 used 10,138 filesystem entries and verified every path, mode, symlink target and file digest. On four runs per method, median copy time was 1.904 s using system cp -cR and 1.092 s with the frozen Rust worker 9145842c76e8, including process startup. A smaller 1,441-file run measured 237.45 ms and 153.37 ms. Neither measurement includes the later lane rebinding, validation, or Go task execution. A first implementation was slower on the build-library tree, prompting a change in how directory work is split among workers.

The source inventory crate independently reproduced a cancellation-cleanup failure with a nonempty read-only staging directory. Its repaired Rust test and existing inventory law passed. The final CLI 95684392cc1e passed the raw clone and actual bridge suites (7 tests, 53 assertions). Sending SIGTERM after a 0555 populated directory appeared in staging yielded exit 130. The destination and all staging entries were absent afterwards, with 4,010 source files still intact. The SDK advises against recursively using the directory clonefile call. This implementation uses it only on leaves.

The declared copy behavior includes symlink and overlap refusals, destination ownership, directory ACL treatment, inherited umask, sticky/setgid bits, and extended attributes compared against system cp. A shared five-root TypeScript compile exited zero with exact input hashes. The 573-material registered successor includes this change, the dashboard indexes, MCP copy removal, and the fleet receipt and held Cargo-source changes. The macOS release is running independently of Linux qualification for e8bcdda6eb91.

[Platform oracle and cancellation evidence](apfs-snapshot-lane-clone.md)

The producer sealed 9d433f7208ebb31fd8952011edbfa116a90f9199205de6977eeb79eb1d0cbce3, and an independent observer matched all 573 selected hashes to physical files and sealed rows. The paired cross-architecture source audit confirmed that the inventory crate remains inside all three target source limits.

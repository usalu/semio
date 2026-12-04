# Component Write Mount Headroom

The failed Energy run wrote in the separate `p20fb6e` mounted lane (device 16777283), while the component driver admitted and monitored only the Rust home image (device 16777247) and host. After the failure the lane was a 25 GiB image with about 9 GiB available; the home and host readings cannot establish the lane’s free bytes at failure. The lane ledger independently shows it grew from 16 to 25 GiB after the failure.

The driver now takes the minimum available across host, home, and each distinct device containing build, target, run, or stage paths. Each path resolves to its nearest existing ancestor, with one statfs per device each sample. Existing root reconciliation is applied only to the root device and cannot inflate a distinct lane’s budget. Pass admission, serial write headroom, and live reserve monitoring all use this minimum. The existing upstream host envelope, cancellation, and custody remain in force. ENOSPC still is not attributed to a specific mount, so no lane-full report was added based on an unproved error source.

The focused live-tree gate suite passed 18 tests and 463 assertions. Schema-backed mount vectors were compared with an independent Python model; tests also cover nonexistent leaves, device deduplication and missing ancestors. No build was run.

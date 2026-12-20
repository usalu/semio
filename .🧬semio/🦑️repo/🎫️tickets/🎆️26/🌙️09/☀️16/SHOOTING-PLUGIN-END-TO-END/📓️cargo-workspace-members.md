# Cargo workspace membership

Python 3 `tomllib` independently parsed both exact root manifests. The d13d snapshot `/Users/ueli/.l/3f08/s/repo/Cargo.toml`, SHA-256 `d63bb5c74765ddca7403c5599d3dae95e4239b8a208eb937ac54c73bf87c5e8d`, contains 982 members and two duplicates: the repo build leases command at zero-based indices 1 and 855, and the repo build serve command at indices 868 and 893. The default-members and exclude arrays contain no duplicates.

The current live `Cargo.toml`, SHA-256 `40c8f298a61552af515683e8d492a6292cd61f3678361bdfb239f3cf6cd69b1c` at inspection, already contains 986 distinct members. The leases and serve commands each occur once at zero-based indices 857 and 896, respectively, in their taxonomy positions; its default-members and exclude arrays are also unique. No source or pinned file was edited, and no managed run was launched. A new capture is needed to use the current manifest; the old d13d result cannot establish future activation success.

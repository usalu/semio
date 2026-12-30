# Workspace lock repair for Layout release

The newer Layout guest failed during descriptor validation because Cargo required a workspace lock refresh. The exact failures were `20261228T141202151Z-56027-cy2rim` and `20261228T141709614Z-68318-wvdq3h`. Cargo reported zero new dependency versions to resolve.

The read-only comparison checked 1,030 workspace manifests against their path dependencies in `20261228T142736297Z-13741-bgs48a`. It identified four missing edges in the WGPU document-opening crate and one missing edge in the plugin host configuration crate. The repair adds those five already-resolved workspace dependencies to `Cargo.lock`. The same audit found no remaining path-dependency mismatch in `20261228T142746410Z-14900-tm36li`.

The corrected retained source is `7803479269b47c0e7c16d96d1888aafd7c500db26820c5fb6ffab2e6d6ec30cc`. It includes the PDF crop-mark source and is held by `20261228T142913144Z-23863-yieorb`. The exact native release `20261228T142913148Z-23862-7z2hso` passed the descriptor lock check, acquired a compiler lane and began compiling real Cargo units. This verifies lock admission while the complete build is still running. The React host preparation is running separately in `20261228T143348058Z-37437-r1u9m0`. The follow-through `20261228T143425748Z-39254-fah3s9` will bind both receipts and prepare a private Pages candidate only after they succeed.

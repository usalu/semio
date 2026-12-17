# Native Replica Merge Import

Installer run `20261217T010312617Z-90796-qggttr`, frozen cut `fb59864584ac`, reports one E0432 in replica engine-follow: it imports `reconcile_workspace_membership` from the apply crate's `merge` module, which does not define or export it. Its new caller uses the function to transform a clean three-way merge specifically when the target is `Cargo.toml`. The current live files have the same mismatch.

The earlier retained outer source `/Users/ueli/.l/3f08/s/source-bf30dda1` has neither import nor call and returns the clean merge bytes directly. No definition was found in the retained compiler cuts searched under `/Users/ueli/.l/3f08/c`. This establishes a divergent caller, not whether the intended helper was deliberately removed or has yet to arrive. The compiler reported no other error in this engine-follow invocation; later crates and feature paths remain unproven. Toolchain owns the source repair. No build or daemon action was taken in this audit.

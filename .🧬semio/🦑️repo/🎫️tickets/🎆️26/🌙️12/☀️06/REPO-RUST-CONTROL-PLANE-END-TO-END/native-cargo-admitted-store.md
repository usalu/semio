# Retained native Cargo store

The native launch admits and stores the compiler directory before recording its launch ledger. Its Cargo and test-rust consumers were resolving the store again from ambient placement for isolated scratch creation, Cargo home, registry preparation, lane selection, and retry hooks. That allowed a changed checkout alias to select a different path after the original admission.

The launch now hands the admitted path to those consumers directly. The Cargo run clones it once before installing child state, while test-rust borrows it for lane and registry preparation. The registry fallback uses the same admitted store. A failure preparing isolated storage also settles the original launch before returning. The Unix original-store test now replaces the checkout-side alias after admission and checks that Cargo home and the held record still name the original store.

Repo run `20261217T041825467Z-49494-rcok5t` passed the three neutral Cargo home cases against SQLite, verified the updated production call sites, and passed scoped whitespace checks with a 128 MB capacity reservation. The Rust suite was outside this verification run.

## Paid Darwin mount seam

The existing detached receipt adapter observes the paid child allocation, exact domain writer and backing file identity under Native journal custody. The Darwin attachment owner can independently bind an image and mount to a kernel inventory. A production issuer still needs an independently funded physical parent and an exclusive writer for the authored dedicated placement to join those observations and publish the backing-to-mount receipt. Current policy calls for a fresh 96 GiB compiler partition, and the detached stage refuses the request above the 32 GiB single-image cap before invoking its platform port. The funded-child path also inherits the directory backend of its issued parent. No host state or storage policy was changed.

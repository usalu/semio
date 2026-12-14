# Rust image pressure

Read-only lease status at approximately 01:04 UTC confirms Native PID 11959 and signed React PID 13948 both hold shared `native-fixed-image:/Users/ueli/Documents/semio/.cache/b/r`. Native holds store/build and exclusive prototype custody for `q7134ea`; signed holds `q380849`. Both had active cargo-growth grants and progressing status. No specific terminal lane or incremental directory was proved safe for manual removal.

The managed route is `repo cache gc --area=unit-cache --dry-run --reclaim=<bytes>` (`cargo-store` also routes to the same Rust image collector); with approved owner action omit `--dry-run`. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` calls the same single-flight `collectRustImageV1` used by admission, explicitly lock-aware for compiler locks, build leases and running builds. It may reclaim eligible unheld units online; the dry-run must establish candidates and amount. General area collection skips Rust while compilers are active; whole-image reclaim needs quiescent custody. Do not remove active lanes or assume host free space expands mounted image capacity.

No data was removed, compilers stopped or collector invoked in this audit.

## Confirmed failure and recovery

The full compiler logs show both descriptor builds failed opening shared unit-cache coordination file `u/s/0.lock` with ENOSPC. The 65-publication test separately failed writing incremental outputs on the same base partition. Individual Native and signed compiler lanes still had 15.2 and 16.1 GiB free, respectively. Both builds exited before the second lease-aware collection. The second collector found eligible idle data and completed with the tool registry and Cargo home intact. Shared partition free space moved from tens of MiB to about 7.2 GiB. Normal Native and signed launches were restarted. The mounted owner test was retried in a managed fresh lane. The original worktree, persistent State and held active compiler lanes were preserved.

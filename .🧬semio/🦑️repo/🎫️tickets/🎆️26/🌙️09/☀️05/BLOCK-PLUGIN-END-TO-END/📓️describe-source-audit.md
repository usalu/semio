# Descriptor prerequisite source audit

Block run `20261229T195959322Z-41069-enfmbp` failed during source admission of the descriptor emitter prerequisite, before descriptor emission. The failed Block cut was subsequently quarantined and removed; the Puzzle frozen path was not available at this audit. This is a live-tree diagnostic, not an inspection of either cut.

Starting at `semio-plugin-describe` in the root Cargo.lock, a conservative dependency traversal finds 572 local package names. It includes all lockfile dependencies rather than proving the exact 548 units selected by the native build. The ticket scanner `🧪️describe-source-audit.ts` used the repository's Rust source closure reader on every discovered local manifest's lib and explicit bin roots, with native macOS/aarch64 cfgs. It found all 572 names, scanned 578 roots, and reported no active unresolved module (`20261229T203120460Z-59197-97t0g0`). The lock traversal's generated name list is under `🗑️generated`.

The previously missing production `borrowed_owner` reference was removed by its owner during this audit. Its separate `#[cfg(test)]` test module was not included in the native non-test scan; the module was restored subsequently and confirmed present by run `20261229T203222468Z-62658-wjo542`. This scan does not prove Cargo feature selection, generated source, compilation, or release freshness.

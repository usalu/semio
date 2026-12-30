# Pack funded cursor test owners

The active cursor module mounts `🧪️tests/🦀️.rs` under `cfg(test)`; the dedicated companion crate mounts the same suite. Its nine direct test `FieldProjectionSource` implementations now explicitly quote checked `16 * (path.len() + 1)` view/key units for their fixed fixture operations. The path quote does not inspect the original value. The native chunk fixture caches the total byte length at construction, so borrowing its text length no longer scans every chunk during a cursor turn.

The previously unmounted `💸️funded.rs` is now mounted once inside the canonical test module. Its existing `Priced<T>` owner and its quote/settlement behavior are unchanged. The main and companion manifests already declare the required dev dependencies; all direct `include_str!` fixture paths exist (20261228T161006139Z-76325-1qanpq). The separate `🧭️projection.rs` has no discovered module or Cargo test mount; its equivalent corpus scenarios already appear in the active `🦀️.rs`, so it was left untouched rather than creating duplicate inactive coverage.

The neutral JSON fixture with SQLite arithmetic and test-source mount check failed before migration (20261228T160829278Z-72960-uwel38) and passed six assertions afterward (20261228T160849057Z-73562-qgi3x7). The actual test-cfg Rust source reader resolved the companion closure including the funded file (18 files, 158835 bytes, 1182 active lines; 20261228T160945076Z-75701-9p1koi). The changed test source SHA was `dfbd67c0b562b79f9658ab8e5f7753266176c8a70ad7d2698db283db5521f21a`.

No Rust compiler or test was run. The source reader and neutral test do not establish that the funded suite compiles or its original-work/portable-byte assertions pass.

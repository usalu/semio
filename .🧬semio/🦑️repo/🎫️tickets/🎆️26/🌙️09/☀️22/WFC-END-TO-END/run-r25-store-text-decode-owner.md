# Store text-IO decoder owner

Browser run 20261220T191612143Z-38367-sou4il failed E0425 at 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/🦀️.rs:48, a fourth consumer of the retired native_decoding path. The text-IO crate already directly depends on semio-framework-value-native-decoding-loan. The one signature now names that exact canonical loan type; no manifest or lock changed.

The failed ff99c524010a snapshot SHA-256 9668b517aa94f8e3bd34e88bde1f1dd83f2782f0dfae28dcf1a0680f17b8e705 equals the latest scanned g1-m14 journal put HLC 1797781748735-000000-g1-m14. The corrected live SHA-256 c96353b738de61ab45301051a8a4a11855eefb13beb5311f0320f6f289b4999f is byte-identical to an earlier verified g1-m18 put HLC 1797776394486-000000-g1-m18. The two versions differ only by the corrected type path.

The Python tomllib owner/manifest test failed before the edit (20261220T193017545Z-77917-2otk51) and passed afterward (20261220T193031844Z-78485-sgjznj). A scoped recursive Rust scan found no remaining literal, grouped/multiline import, or common decoding alias of the obsolete path in framework/modules and OS (runs 20261220T193049878Z-79166-cjedgn and 20261220T193144159Z-81505-ve0in8); this is not macro-expansion coverage. Scoped repo limits reported nothing near or over, with fleet memory data unavailable. Native compiler verification remains pending.

Browser session 89087 emitted a real Cargo compiler-artifact for semio_os_store_text_io from snapshot f3892586ad27 with fresh:false, producing rlib and rmeta under q98665c/prototype/build/semio-os-store-text-io/765a97b3c4c45f24/out. This clears the exact E0425 for that captured build, not the full browser scenario.

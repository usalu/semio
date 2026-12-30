# Cargo lock restoration evidence

The root lock was regenerated on 2026-12-26 21:54 UTC. No immediate pre-write copy was captured. The independent evidence is the committed HEAD lock and the 2026-12-25 01:49 UTC locked Cargo metadata run at `/Users/ueli/Library/Caches/semio/state/3f08bbea/f/runs/20261225T014933270Z-34336-gmhk4j/output.log`. The latter inventories package versions but predates subsequent WIP. Neither proves the live lock immediately before regeneration.

Among changed external package/source groups, 177 have identical version sets in HEAD and the metadata inventory; 1 have missing or conflicting evidence. Agreement is a candidate for targeted restoration, not proof against later updates. Preserve ambiguous groups until post-December-25 evidence establishes them. A safe restoration must preserve local package rows and validate resolution using repo-managed Cargo; no precise update has been run.

| Package | Source | HEAD | Dec 25 metadata | Current | Evidence |
| --- | --- | --- | --- | --- | --- |
| accesskit_atspi_common | registry+https://github.com/rust-lang/crates.io-index | 0.21.0 | 0.21.0 | 0.21.2 | prior sources agree |
| accesskit_consumer | registry+https://github.com/rust-lang/crates.io-index | 0.39.1 | 0.39.1 | 0.39.3 | prior sources agree |
| accesskit_ios | registry+https://github.com/rust-lang/crates.io-index | 0.2.1 | 0.2.1 | 0.3.0 | prior sources agree |
| accesskit_macos | registry+https://github.com/rust-lang/crates.io-index | 0.27.1 | 0.27.1 | 0.27.3 | prior sources agree |
| accesskit_unix | registry+https://github.com/rust-lang/crates.io-index | 0.24.0 | 0.24.0 | 0.24.2 | prior sources agree |
| accesskit_windows | registry+https://github.com/rust-lang/crates.io-index | 0.35.1 | 0.35.1 | 0.35.3 | prior sources agree |
| accesskit_winit | registry+https://github.com/rust-lang/crates.io-index | 0.34.1 | 0.34.1 | 0.34.3 | prior sources agree |
| accesskit | registry+https://github.com/rust-lang/crates.io-index | 0.25.1 | 0.25.1 | 0.25.2 | prior sources agree |
| ahash | registry+https://github.com/rust-lang/crates.io-index | 0.8.12 | 0.8.12 | 0.8.17 | prior sources agree |
| allocator-api2 | registry+https://github.com/rust-lang/crates.io-index | 0.2.21 | 0.2.21 | 0.2.22 | prior sources agree |
| android-activity | registry+https://github.com/rust-lang/crates.io-index | 0.6.1 | 0.6.1 | 0.6.2 | prior sources agree |
| android-properties | registry+https://github.com/rust-lang/crates.io-index | 0.2.2 | 0.2.2 | — | prior sources agree |
| android_system_properties | registry+https://github.com/rust-lang/crates.io-index | 0.1.6 | 0.1.6 | 0.1.7 | prior sources agree |
| anyhow | registry+https://github.com/rust-lang/crates.io-index | 1.0.104 | 1.0.104 | 1.0.105 | prior sources agree |
| arrayvec | registry+https://github.com/rust-lang/crates.io-index | 0.7.8 | 0.7.8 | 0.7.9 | prior sources agree |
| async-executor | registry+https://github.com/rust-lang/crates.io-index | 1.14.0 | 1.14.0 | 1.14.1 | prior sources agree |
| async-fs | registry+https://github.com/rust-lang/crates.io-index | 2.2.0 | 2.2.0 | 2.3.0 | prior sources agree |
| async-io | registry+https://github.com/rust-lang/crates.io-index | 2.6.0 | 2.6.0 | 2.7.0 | prior sources agree |
| async-lock | registry+https://github.com/rust-lang/crates.io-index | 3.4.2 | 3.4.2 | 3.5.0 | prior sources agree |
| async-process | registry+https://github.com/rust-lang/crates.io-index | 2.5.0 | 2.5.0 | 2.6.0 | prior sources agree |
| async-signal | registry+https://github.com/rust-lang/crates.io-index | 0.2.14 | 0.2.14 | 0.2.15 | prior sources agree |
| async-task | registry+https://github.com/rust-lang/crates.io-index | 4.7.1 | 4.7.1 | 4.8.0 | prior sources agree |
| async-trait | registry+https://github.com/rust-lang/crates.io-index | 0.1.92 | 0.1.92 | 0.1.95 | prior sources agree |
| autocfg | registry+https://github.com/rust-lang/crates.io-index | 1.5.1 | 1.5.1 | 1.5.2 | prior sources agree |
| blake3 | registry+https://github.com/rust-lang/crates.io-index | 1.8.7 | 1.8.7 | 1.8.9 | prior sources agree |
| bumpalo | registry+https://github.com/rust-lang/crates.io-index | 3.20.3 | 3.20.3 | 3.20.4 | prior sources agree |
| byteorder | registry+https://github.com/rust-lang/crates.io-index | 1.5.0 | 1.5.0 | 1.5.1 | prior sources agree |
| bytes | registry+https://github.com/rust-lang/crates.io-index | 1.12.1 | 1.12.1 | 1.12.2 | prior sources agree |
| cc | registry+https://github.com/rust-lang/crates.io-index | 1.8.0 | 1.8.0 | 1.16.0 | prior sources agree |
| chrono | registry+https://github.com/rust-lang/crates.io-index | 0.4.45 | 0.4.45 | 0.4.46 | prior sources agree |
| clipboard-win | registry+https://github.com/rust-lang/crates.io-index | 5.4.1 | 5.4.1 | 5.5.1 | prior sources agree |
| combine | registry+https://github.com/rust-lang/crates.io-index | 4.6.9 | 4.6.9 | — | prior sources agree |
| constant_time_eq | registry+https://github.com/rust-lang/crates.io-index | 0.4.2 | 0.4.2 | 0.6.2 | prior sources agree |
| cpufeatures | registry+https://github.com/rust-lang/crates.io-index | 0.2.17, 0.3.1 | 0.2.17, 0.3.1 | 0.2.17, 0.3.2 | prior sources agree |
| crc32fast | registry+https://github.com/rust-lang/crates.io-index | 1.5.2 | 1.5.2 | 1.5.6 | prior sources agree |
| encoding_rs | registry+https://github.com/rust-lang/crates.io-index | 0.8.42 | 0.8.42 | 0.8.44 | prior sources agree |
| errno | registry+https://github.com/rust-lang/crates.io-index | 0.3.14 | 0.3.14 | 0.3.15 | prior sources agree |
| find-msvc-tools | registry+https://github.com/rust-lang/crates.io-index | 0.1.14 | 0.1.14 | 0.1.18 | prior sources agree |
| flate2 | registry+https://github.com/rust-lang/crates.io-index | 1.1.10 | 1.1.10 | 1.1.11 | prior sources agree |
| fontconfig-parser | registry+https://github.com/rust-lang/crates.io-index | 0.5.8 | 0.5.8 | 0.5.9 | prior sources agree |
| form_urlencoded | registry+https://github.com/rust-lang/crates.io-index | 1.2.2 | 1.2.2 | 1.2.3 | prior sources agree |
| fs-set-times | registry+https://github.com/rust-lang/crates.io-index | 0.20.3 | 0.20.3 | 0.20.4 | prior sources agree |
| futures-lite | registry+https://github.com/rust-lang/crates.io-index | 2.6.1 | 2.6.1 | 2.7.0 | prior sources agree |
| getrandom | registry+https://github.com/rust-lang/crates.io-index | 0.2.17, 0.3.4, 0.4.3 | 0.2.17, 0.3.4, 0.4.3 | 0.2.17, 0.3.4, 0.4.4 | prior sources agree |
| hashbrown | registry+https://github.com/rust-lang/crates.io-index | 0.15.5, 0.16.1, 0.17.1 | 0.15.5, 0.16.1, 0.17.1 | 0.15.5, 0.16.1, 0.17.2 | prior sources agree |
| httpdate | registry+https://github.com/rust-lang/crates.io-index | 1.0.3 | 1.0.3 | 1.0.4 | prior sources agree |
| http | registry+https://github.com/rust-lang/crates.io-index | 1.5.0 | 1.5.0 | 1.6.0 | prior sources agree |
| hyper-util | registry+https://github.com/rust-lang/crates.io-index | 0.1.21 | 0.1.21 | 0.1.22 | prior sources agree |
| hyper | registry+https://github.com/rust-lang/crates.io-index | 1.12.0 | 1.12.0 | 1.13.1 | prior sources agree |
| icu_collections | registry+https://github.com/rust-lang/crates.io-index | 2.3.0 | 2.3.0 | 2.4.0 | prior sources agree |
| icu_locale_core | registry+https://github.com/rust-lang/crates.io-index | 2.3.0 | 2.3.0 | 2.4.0 | prior sources agree |
| icu_normalizer_data | registry+https://github.com/rust-lang/crates.io-index | 2.3.0 | 2.3.0 | 2.4.0 | prior sources agree |
| icu_normalizer | registry+https://github.com/rust-lang/crates.io-index | 2.3.0 | 2.3.0 | 2.4.0 | prior sources agree |
| icu_properties_data | registry+https://github.com/rust-lang/crates.io-index | 2.3.0 | 2.3.0 | 2.4.0 | prior sources agree |
| icu_properties | registry+https://github.com/rust-lang/crates.io-index | 2.3.0 | 2.3.0 | 2.4.0 | prior sources agree |
| icu_provider | registry+https://github.com/rust-lang/crates.io-index | 2.3.1 | 2.3.1 | 2.4.0 | prior sources agree |
| image-webp | registry+https://github.com/rust-lang/crates.io-index | 0.2.4 | 0.2.4 | 0.2.5 | prior sources agree |
| indexmap | registry+https://github.com/rust-lang/crates.io-index | 2.14.2 | 2.14.2 | 2.15.0 | prior sources agree |
| io-extras | registry+https://github.com/rust-lang/crates.io-index | 0.19.0 | 0.19.0 | 0.19.1 | prior sources agree |
| io-lifetimes | registry+https://github.com/rust-lang/crates.io-index | 2.0.4, 3.0.1 | 2.0.4, 3.0.1 | 2.0.4, 3.0.2 | prior sources agree |
| ipnet | registry+https://github.com/rust-lang/crates.io-index | 2.12.2 | 2.12.2 | 2.12.3 | prior sources agree |
| itoa | registry+https://github.com/rust-lang/crates.io-index | 1.0.18 | 1.0.18 | 1.0.19 | prior sources agree |
| jni-macros | registry+https://github.com/rust-lang/crates.io-index | 0.22.4 | 0.22.4 | 0.22.5 | prior sources agree |
| jni | registry+https://github.com/rust-lang/crates.io-index | 0.22.4 | 0.22.4 | 0.22.5 | prior sources agree |
| js-sys | registry+https://github.com/rust-lang/crates.io-index | 0.3.106 | 0.3.106 | 0.3.108 | prior sources agree |
| kurbo | registry+https://github.com/rust-lang/crates.io-index | 0.11.3, 0.13.1 | 0.11.3, 0.13.1 | 0.11.3, 0.13.2 | prior sources agree |
| litrs | registry+https://github.com/rust-lang/crates.io-index | 1.0.1 | 1.0.1 | 1.1.0 | prior sources agree |
| log | registry+https://github.com/rust-lang/crates.io-index | 0.4.34 | 0.4.34 | 0.4.35 | prior sources agree |
| memchr | registry+https://github.com/rust-lang/crates.io-index | 2.8.3 | 2.8.3 | 2.8.4 | prior sources agree |
| memmap2 | registry+https://github.com/rust-lang/crates.io-index | 0.9.11 | 0.9.11 | 0.9.12 | prior sources agree |
| mime | registry+https://github.com/rust-lang/crates.io-index | 0.3.17 | 0.3.17 | 0.3.18 | prior sources agree |
| mio | registry+https://github.com/rust-lang/crates.io-index | 1.2.4 | 1.2.4 | 1.2.6 | prior sources agree |
| moxcms | registry+https://github.com/rust-lang/crates.io-index | 0.8.1 | 0.8.1 | 0.8.2 | prior sources agree |
| neo4rs | registry+https://github.com/rust-lang/crates.io-index | 0.8.0 | 0.8.0 | 0.8.1 | prior sources agree |
| ordered-float | registry+https://github.com/rust-lang/crates.io-index | 5.5.0 | 5.5.0 | 5.5.1 | prior sources agree |
| ordered-stream | registry+https://github.com/rust-lang/crates.io-index | 0.2.0 | 0.2.0 | 0.2.1 | prior sources agree |
| pin-project-internal | registry+https://github.com/rust-lang/crates.io-index | 1.1.13 | 1.1.13 | 1.2.0 | prior sources agree |
| pin-project | registry+https://github.com/rust-lang/crates.io-index | 1.1.13 | 1.1.13 | 1.2.0 | prior sources agree |
| polling | registry+https://github.com/rust-lang/crates.io-index | 3.11.0 | 3.11.0 | 3.12.0 | prior sources agree |
| postcard | registry+https://github.com/rust-lang/crates.io-index | 1.1.3 | 1.1.3 | 1.2.0 | prior sources agree |
| proc-macro2 | registry+https://github.com/rust-lang/crates.io-index | 1.0.107 | 1.0.107 | 1.0.112 | prior sources agree |
| pxfm | registry+https://github.com/rust-lang/crates.io-index | 0.1.30 | 0.1.30 | 0.2.4 | prior sources agree |
| r-efi | registry+https://github.com/rust-lang/crates.io-index | 5.3.0, 6.0.0 | 5.3.0, 6.0.0 | 5.3.0, 7.2.0 | prior sources agree |
| rand | registry+https://github.com/rust-lang/crates.io-index | 0.10.3, 0.8.8, 0.9.5 | 0.10.3, 0.8.8, 0.9.5 | 0.10.5, 0.8.8, 0.9.5 | prior sources agree |
| read-fonts | registry+https://github.com/rust-lang/crates.io-index | 0.29.3, 0.39.2, 0.41.0 | 0.29.3, 0.39.2, 0.41.0 | 0.29.3, 0.39.2, 0.47.0 | prior sources agree |
| redox_syscall | registry+https://github.com/rust-lang/crates.io-index | 0.4.1, 0.5.18, 0.9.4 | 0.4.1, 0.5.18, 0.9.4 | 0.4.1, 0.5.18, 0.9.5 | prior sources agree |
| regalloc2 | registry+https://github.com/rust-lang/crates.io-index | 0.15.2 | 0.15.2 | 0.15.4 | prior sources agree |
| regex-automata | registry+https://github.com/rust-lang/crates.io-index | 0.4.18 | 0.4.18 | 0.4.19 | prior sources agree |
| regex-syntax | registry+https://github.com/rust-lang/crates.io-index | 0.8.11 | 0.8.11 | 0.8.12 | prior sources agree |
| regex | registry+https://github.com/rust-lang/crates.io-index | 1.13.1 | 1.13.1 | 1.13.2 | prior sources agree |
| roxmltree | registry+https://github.com/rust-lang/crates.io-index | 0.20.0, 0.21.1 | 0.20.0, 0.21.1 | 0.20.0, 0.21.3 | prior sources agree |
| rustc-hash | registry+https://github.com/rust-lang/crates.io-index | 1.1.0, 2.1.3 | 1.1.0, 2.1.3 | 1.1.0, 2.1.5 | prior sources agree |
| rustix | registry+https://github.com/rust-lang/crates.io-index | 0.38.44, 1.1.5 | 0.38.44, 1.1.5 | 0.38.44, 1.1.6 | prior sources agree |
| rustls-pki-types | registry+https://github.com/rust-lang/crates.io-index | 1.15.1 | 1.15.1 | 1.16.0 | prior sources agree |
| rustls-webpki | registry+https://github.com/rust-lang/crates.io-index | 0.103.15 | 0.103.15 | 0.103.17 | prior sources agree |
| rustls | registry+https://github.com/rust-lang/crates.io-index | 0.23.46 | 0.23.46 | 0.23.49 | prior sources agree |
| same-file | registry+https://github.com/rust-lang/crates.io-index | 1.0.6 | 1.0.6 | — | prior sources agree |
| schannel | registry+https://github.com/rust-lang/crates.io-index | 0.1.29 | 0.1.29 | 0.1.31 | prior sources agree |
| serde_core | registry+https://github.com/rust-lang/crates.io-index | 1.0.229 | 1.0.229 | 1.0.230 | prior sources agree |
| serde_derive | registry+https://github.com/rust-lang/crates.io-index | 1.0.229 | 1.0.229 | 1.0.230 | prior sources agree |
| serde_json | registry+https://github.com/rust-lang/crates.io-index | 1.0.154 | 1.0.154 | 1.0.157 | prior sources agree |
| serde_spanned | registry+https://github.com/rust-lang/crates.io-index | 1.1.2 | 1.1.2 | 1.1.3 | prior sources agree |
| serde | registry+https://github.com/rust-lang/crates.io-index | 1.0.229 | 1.0.229 | 1.0.230 | prior sources agree |
| signal-hook-registry | registry+https://github.com/rust-lang/crates.io-index | 1.4.8 | 1.4.8 | 1.4.9 | prior sources agree |
| simd_cesu8 | registry+https://github.com/rust-lang/crates.io-index | 1.2.0 | 1.2.0 | 1.2.1 | prior sources agree |
| siphasher | registry+https://github.com/rust-lang/crates.io-index | 1.0.4 | 1.0.4 | 1.0.6 | prior sources agree |
| skrifa | registry+https://github.com/rust-lang/crates.io-index | 0.31.3, 0.42.1, 0.44.0 | 0.31.3, 0.42.1, 0.44.0 | 0.31.3, 0.42.1, 0.50.0 | prior sources agree |
| smallvec | registry+https://github.com/rust-lang/crates.io-index | 1.16.3 | 1.16.3 | 1.16.7 | prior sources agree |
| socket2 | registry+https://github.com/rust-lang/crates.io-index | 0.6.5 | 0.6.5 | 0.6.7 | prior sources agree |
| spinning_top | registry+https://github.com/rust-lang/crates.io-index | 0.3.0 | 0.3.0 | 0.3.1 | prior sources agree |
| svgtypes | registry+https://github.com/rust-lang/crates.io-index | 0.15.3, 0.16.1 | 0.15.3, 0.16.1 | 0.15.3, 0.16.2 | prior sources agree |
| swash | registry+https://github.com/rust-lang/crates.io-index | 0.2.10 | 0.2.10 | 0.2.11 | prior sources agree |
| sync_wrapper | registry+https://github.com/rust-lang/crates.io-index | 1.0.2 | 1.0.2 | 1.0.3 | prior sources agree |
| syn | registry+https://github.com/rust-lang/crates.io-index | 1.0.109, 2.0.119, 3.0.9 | 1.0.109, 2.0.119, 3.0.9 | 1.0.109, 2.0.119, 3.0.10 | prior sources agree |
| target-lexicon | registry+https://github.com/rust-lang/crates.io-index | 0.13.5 | 0.13.5 | 0.13.6 | prior sources agree |
| thiserror-impl | registry+https://github.com/rust-lang/crates.io-index | 1.0.69, 2.0.21 | 1.0.69, 2.0.21 | 1.0.69, 2.0.24 | prior sources agree |
| thiserror | registry+https://github.com/rust-lang/crates.io-index | 1.0.69, 2.0.21 | 1.0.69, 2.0.21 | 1.0.69, 2.0.24 | prior sources agree |
| tinystr | registry+https://github.com/rust-lang/crates.io-index | 0.7.6, 0.8.4 | 0.7.6, 0.8.4 | 0.7.6, 0.8.5 | prior sources agree |
| tokio | registry+https://github.com/rust-lang/crates.io-index | 1.53.3 | 1.53.3 | 1.55.0 | prior sources agree |
| toml_datetime | registry+https://github.com/rust-lang/crates.io-index | 0.7.5+spec-1.1.0, 1.1.2+spec-1.1.0 | 0.7.5+spec-1.1.0, 1.1.2+spec-1.1.0 | 0.7.5+spec-1.1.0, 1.1.3+spec-1.1.0 | prior sources agree |
| toml_edit | registry+https://github.com/rust-lang/crates.io-index | 0.25.17+spec-1.1.0 | 0.25.17+spec-1.1.0 | 0.25.22+spec-1.1.0 | prior sources agree |
| toml_parser | registry+https://github.com/rust-lang/crates.io-index | 1.1.5+spec-1.1.0 | 1.1.5+spec-1.1.0 | 1.1.7+spec-1.1.0 | prior sources agree |
| toml_writer | registry+https://github.com/rust-lang/crates.io-index | 1.1.3+spec-1.1.0 | 1.1.3+spec-1.1.0 | 1.2.0+spec-1.1.0 | prior sources agree |
| tracing-attributes | registry+https://github.com/rust-lang/crates.io-index | 0.1.31 | 0.1.31 | 0.1.32 | prior sources agree |
| tracing-core | registry+https://github.com/rust-lang/crates.io-index | 0.1.36 | 0.1.36 | 0.1.37 | prior sources agree |
| tracing | registry+https://github.com/rust-lang/crates.io-index | 0.1.44 | 0.1.44 | 0.1.45 | prior sources agree |
| unicode-normalization | registry+https://github.com/rust-lang/crates.io-index | 0.1.25 | 0.1.25 | 0.1.26 | prior sources agree |
| unicode-properties | registry+https://github.com/rust-lang/crates.io-index | 0.1.4 | 0.1.4 | 0.1.5 | prior sources agree |
| unicode-script | registry+https://github.com/rust-lang/crates.io-index | 0.5.8 | 0.5.8 | 0.5.9 | prior sources agree |
| unicode-segmentation | registry+https://github.com/rust-lang/crates.io-index | 1.13.3 | 1.13.3 | 1.14.0 | prior sources agree |
| unicode-width | registry+https://github.com/rust-lang/crates.io-index | 0.2.2 | 0.2.2 | 0.2.3 | prior sources agree |
| url | registry+https://github.com/rust-lang/crates.io-index | 2.5.8 | 2.5.8 | 2.5.9 | prior sources agree |
| utf8_iter | registry+https://github.com/rust-lang/crates.io-index | 1.0.4 | 1.0.4 | 1.1.0 | prior sources agree |
| utf_types | registry+https://github.com/rust-lang/crates.io-index | — | — | 1.0.0 | ambiguous |
| uuid | registry+https://github.com/rust-lang/crates.io-index | 1.28.0 | 1.28.0 | 1.30.0 | prior sources agree |
| walkdir | registry+https://github.com/rust-lang/crates.io-index | 2.5.0 | 2.5.0 | — | prior sources agree |
| wasm-bindgen-futures | registry+https://github.com/rust-lang/crates.io-index | 0.4.79 | 0.4.79 | 0.4.81 | prior sources agree |
| wasm-bindgen-macro-support | registry+https://github.com/rust-lang/crates.io-index | 0.2.129 | 0.2.129 | 0.2.131 | prior sources agree |
| wasm-bindgen-macro | registry+https://github.com/rust-lang/crates.io-index | 0.2.129 | 0.2.129 | 0.2.131 | prior sources agree |
| wasm-bindgen-shared | registry+https://github.com/rust-lang/crates.io-index | 0.2.129 | 0.2.129 | 0.2.131 | prior sources agree |
| wasm-bindgen | registry+https://github.com/rust-lang/crates.io-index | 0.2.129 | 0.2.129 | 0.2.131 | prior sources agree |
| wasm-encoder | registry+https://github.com/rust-lang/crates.io-index | 0.247.0, 0.252.0, 0.262.0 | 0.247.0, 0.252.0, 0.262.0 | 0.247.0, 0.252.0, 0.264.0 | prior sources agree |
| wasmparser | registry+https://github.com/rust-lang/crates.io-index | 0.247.0, 0.252.0, 0.262.0 | 0.247.0, 0.252.0, 0.262.0 | 0.247.0, 0.252.0, 0.264.0 | prior sources agree |
| wast | registry+https://github.com/rust-lang/crates.io-index | 262.0.0, 35.0.2 | 262.0.0, 35.0.2 | 264.0.0, 35.0.2 | prior sources agree |
| wat | registry+https://github.com/rust-lang/crates.io-index | 1.262.0 | 1.262.0 | 1.264.0 | prior sources agree |
| web-sys | registry+https://github.com/rust-lang/crates.io-index | 0.3.106 | 0.3.106 | 0.3.108 | prior sources agree |
| webpki-roots | registry+https://github.com/rust-lang/crates.io-index | 0.26.11, 1.0.9 | 0.26.11, 1.0.9 | 0.26.11, 1.0.12 | prior sources agree |
| windows-link | registry+https://github.com/rust-lang/crates.io-index | 0.2.1 | 0.2.1 | 0.100.0, 0.101.0, 0.2.1 | prior sources agree |
| windows-sys | registry+https://github.com/rust-lang/crates.io-index | 0.48.0, 0.52.0, 0.59.0, 0.60.2, 0.61.2 | 0.48.0, 0.52.0, 0.59.0, 0.60.2, 0.61.2 | 0.101.0, 0.48.0, 0.52.0, 0.59.0, 0.61.2 | prior sources agree |
| windows-targets | registry+https://github.com/rust-lang/crates.io-index | 0.48.5, 0.52.6, 0.53.5 | 0.48.5, 0.52.6, 0.53.5 | 0.48.5, 0.52.6 | prior sources agree |
| windows_aarch64_gnullvm | registry+https://github.com/rust-lang/crates.io-index | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6 | prior sources agree |
| windows_aarch64_msvc | registry+https://github.com/rust-lang/crates.io-index | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6 | prior sources agree |
| windows_i686_gnullvm | registry+https://github.com/rust-lang/crates.io-index | 0.52.6, 0.53.1 | 0.52.6, 0.53.1 | 0.52.6 | prior sources agree |
| windows_i686_gnu | registry+https://github.com/rust-lang/crates.io-index | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6 | prior sources agree |
| windows_i686_msvc | registry+https://github.com/rust-lang/crates.io-index | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6 | prior sources agree |
| windows_x86_64_gnullvm | registry+https://github.com/rust-lang/crates.io-index | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6 | prior sources agree |
| windows_x86_64_gnu | registry+https://github.com/rust-lang/crates.io-index | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6 | prior sources agree |
| windows_x86_64_msvc | registry+https://github.com/rust-lang/crates.io-index | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6, 0.53.1 | 0.48.5, 0.52.6 | prior sources agree |
| winnow | registry+https://github.com/rust-lang/crates.io-index | 0.7.15, 1.0.4 | 0.7.15, 1.0.4 | 0.7.15, 1.0.5 | prior sources agree |
| winx | registry+https://github.com/rust-lang/crates.io-index | 0.36.4 | 0.36.4 | 0.36.5 | prior sources agree |
| xcursor | registry+https://github.com/rust-lang/crates.io-index | 0.3.11 | 0.3.11 | 0.3.12 | prior sources agree |
| yazi | registry+https://github.com/rust-lang/crates.io-index | 0.2.1 | 0.2.1 | 0.2.2 | prior sources agree |
| yoke | registry+https://github.com/rust-lang/crates.io-index | 0.8.3 | 0.8.3 | 0.8.4 | prior sources agree |
| zbus_names | registry+https://github.com/rust-lang/crates.io-index | 4.3.4 | 4.3.4 | 4.3.5 | prior sources agree |
| zcheapstr | registry+https://github.com/rust-lang/crates.io-index | 1.1.0 | 1.1.0 | 1.4.0 | prior sources agree |
| zerocopy-derive | registry+https://github.com/rust-lang/crates.io-index | 0.8.63 | 0.8.63 | 0.8.66 | prior sources agree |
| zerocopy | registry+https://github.com/rust-lang/crates.io-index | 0.8.63 | 0.8.63 | 0.8.66 | prior sources agree |
| zeroize | registry+https://github.com/rust-lang/crates.io-index | 1.9.1 | 1.9.1 | 1.9.2 | prior sources agree |
| zerovec-derive | registry+https://github.com/rust-lang/crates.io-index | 0.11.6 | 0.11.6 | 0.11.7 | prior sources agree |
| zerovec | registry+https://github.com/rust-lang/crates.io-index | 0.11.8 | 0.11.8 | 0.11.9 | prior sources agree |
| zlib-rs | registry+https://github.com/rust-lang/crates.io-index | 0.6.8 | 0.6.8 | 0.6.10 | prior sources agree |
| zstd-safe | registry+https://github.com/rust-lang/crates.io-index | 7.3.0 | 7.3.0 | 7.4.2 | prior sources agree |
| zstd-sys | registry+https://github.com/rust-lang/crates.io-index | 2.1.1+zstd.1.5.7 | 2.1.1+zstd.1.5.7 | 2.2.1+zstd.1.6.0 | prior sources agree |
| zstd | registry+https://github.com/rust-lang/crates.io-index | 0.13.3 | 0.13.3 | 0.13.6 | prior sources agree |
| zune-core | registry+https://github.com/rust-lang/crates.io-index | 0.4.12, 0.5.3 | 0.4.12, 0.5.3 | 0.4.12, 0.5.6 | prior sources agree |
| zune-jpeg | registry+https://github.com/rust-lang/crates.io-index | 0.4.21, 0.5.15 | 0.4.21, 0.5.15 | 0.4.21, 0.5.19 | prior sources agree |
| zvariant_derive | registry+https://github.com/rust-lang/crates.io-index | 5.15.0 | 5.15.0 | 5.15.1 | prior sources agree |
| zvariant | registry+https://github.com/rust-lang/crates.io-index | 5.15.0 | 5.15.0 | 5.15.1 | prior sources agree |

## Authenticated newer reference and candidate

The later authenticated ledger identifies blob `ef306493825f4ddc95842e51799c2af49e1c0b7e2b2d76dae3ef2dd00926ba0c`, verified at 883,452 bytes and matching SHA-256. Its 709 external rows all appear in the December 25 metadata inventory. The current regenerated lock contains 1,420 local rows; 122 shared local rows differ from the authenticated blob, four local names occur only in the current lock, and 45 occur only in the blob. Those differences can represent unrelated WIP and are not assumed to be safe to discard.

The generated candidate keeps all current local rows, the 45 reference-only local rows conservatively, all authenticated external rows, and current `kurbo 0.13.2` as the one extra external row required by dependency references. A structural scan found no missing or ambiguous dependency references. This is not a Cargo resolution or build verification: manifest compatibility, stale retained packages, and relevant later changes remain unverified. The candidate SHA-256 is `8a098c402ea2403cf7c9e2a2738b5bb6cb1b270a79f8b8006c0ea325762cb8c7`; the live lock was `3429d3e3d0fb648142bb8417ba57da87af2c6ae66944d27779ae02feee3e467a` when read. Generated report lists the preserved rows. The live lock was not replaced.

## Resolved using the shared worktree ledger

The recent shared journal from `g1-server` identifies the same 883,452-byte lock as the independent `g1-m18` event. Both name SHA-256 `ef306493825f4ddc95842e51799c2af49e1c0b7e2b2d76dae3ef2dd00926ba0c`. Read-only comparison matched that blob’s external package records to the December 25 locked resolution and retained every local package row from the live lock.

Cargo’s `resolver.lockfile-path` config let the installed resolver work entirely on the ticket candidate. The earlier command-line flag was removed upstream. The pinned reconciliation resolved the one compatible `kurbo` version conflict, removed the regeneration-only `0.13.2`, and updated the two newly authored local dependency rows. The resulting candidate has no external package row added, removed or changed compared with the recovered shared lock, and no local package row added or removed compared with the live lock. Cargo completed locked and offline metadata for the candidate in run `20261226T220914815Z-89347-532eut`. [Cargo resolver configuration](https://doc.rust-lang.org/nightly/cargo/reference/config.html#resolverlockfile-path), [Cargo tracking issue](https://github.com/rust-lang/cargo/issues/14421)

The installation in run `20261226T221000287Z-91615-0kgt9k` checked the shared lock’s exact prior digest, saved the regeneration as ticket evidence, replaced the file atomically, and reread the expected digest `810447df2e6c6731ba3e7b6c84562e4869070acba4f391aa59cd9545fc884841`. This validates dependency resolution only. Native compilation and execution remain outstanding.

The ordinary root and hub manifests passed locked offline metadata in runs `20261226T221011530Z-91925-wvvw9k` and `20261226T221024915Z-92290-leed2n`. The independent Note workspace needed its own lock update. Detached `cargo update --workspace --offline` introduced only `semio-os-store-snapshot-receiving` and the two expected local dependency records. Every external package row was byte-equivalent when parsed as TOML. Locked metadata for the detached Note lock succeeded for `aarch64-apple-darwin` in run `20261226T221255880Z-96185-4wsyqf`; Cargo fetched the existing pinned `pxfm 0.2.4`, which was absent from the local cache. Atomic installation verified both the original and the new digest in run `20261226T221338454Z-97367-3ys8j1`. The scoped Note and receiver manifest limits are clean.

### Superseded native metadata receipts

The following completed Cargo metadata outputs were replaced by digest receipts after the validated media and interop graphs superseded them. The recent interop and fixture-sweep metadata, dependency candidates, and execution logs were retained.

| Generated name | Bytes | SHA-256 |
| --- | ---: | --- |
| `meta.json` | 25,495,685 | `79e1d4a5f1b56fc26657850b1885cdf339cc06064413863e0afbb4e0191667f7` |
| `root.json` | 25,495,685 | `79e1d4a5f1b56fc26657850b1885cdf339cc06064413863e0afbb4e0191667f7` |
| `media/root.json` | 24,439,908 | `bf4d0483eae8ce394a10dac410629a73cc1eb898b7af9d8e1f61cf98a2c041cb` |
| `media/hub.json` | 88,753,920 | `c822abb582bd57d247dcf21dd244c631b5137ba8620dbb88ab926689c3e08d25` |
| `media/note.json` | 15,319,099 | `94abfd75863b613f92ffd05c993d23c9b53030840262160eb11657b1ac8d7b39` |
| `media/bridge.json` | 14,546,328 | `e7a0fd4062e7f0675348e80917a974bc4b444c898483b0b37ef6db60bcdb3202` |
| `note/out.json` | 15,313,448 | `1620ac6193b4629ba614c46547ad660f176e954029e38113a75357f7f3c5148a` |
| `bridge/live.json` | 14,540,677 | `e5efdb8bd4e22b88dc558653fe9073f324a78f97cd27c9ca2523825fa18aebfd` |
| `bridge/meta.json` | 14,540,677 | `e5efdb8bd4e22b88dc558653fe9073f324a78f97cd27c9ca2523825fa18aebfd` |

### Writer bridge and Trinity graph

Cargo first reproduced both standalone lock drifts under `--locked`. The current files were separately reconciled with workspace-only changes. Full locked macOS metadata then passed for Writer bridge (1,078 packages) and Trinity graph (935 packages) in runs `20261227T001310375Z-87381-2hhgpu` and `20261227T001310375Z-87382-oto69n`. The online verification fetched two already-pinned crates missing from the local cache. Python’s TOML reader found exact equality of every external package row and no local removal. Writer added 14 and changed nine local rows. Trinity added 15 and changed 106 local rows. Digest-guarded atomic installation verified both output hashes in `20261227T001408282Z-88647-pz7u9k`.

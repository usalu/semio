# Worker Shutdown Test Selector Audit

`repo test-rust semio_renderer_wgpu_shell_tests_chrome_1::ui_command_wiring_tests::worker_shutdown_retires_each_registered_surface` selects the native-only test. The persistent crate root `🧊️wgpu/🌈️shell-tests-chrome-1/🦀️.rs` mounts `ui_command_wiring_tests` under `cfg(all(test, not(target_arch = "wasm32")))`; its parent test module directly includes the leaf. The package is `semio-renderer-wgpu-shell-tests-chrome-1` and its manifest is `🧊️wgpu/🌈️shell-tests-chrome-1/📦️packages/🦀️rust/Cargo.toml`.

A manual census of crate root, parent and its 11 direct included files yielded 13 files, 195,303 bytes and 2,816 physical lines, below the declared 32 files, 262,144 bytes and 4,000 active lines. This is not a full admission scan. No compilation or test ran.

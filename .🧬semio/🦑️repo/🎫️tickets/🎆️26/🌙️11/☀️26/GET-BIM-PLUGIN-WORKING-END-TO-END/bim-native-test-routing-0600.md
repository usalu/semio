# Native test routing, 2026-12-30 06:00 UTC

The active viewport run `20261230T052824861Z-18351-qlabap` still reports `running`, with the last output `still checking managed tools rust` and no completed test verdict. Its requested file belongs to the BIM viewport gesture suite; it is not either separate library test below. A successful result there would not establish these cases.

The capture test is `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/🎟️capture/🧪️tests/🦀️.rs`, nested by `🧿️original/🦀️.rs` as `original_capture::tests`, in package `semio-plugin-window-config-original`. The named new case is `original_capture::tests::original_window_reference_does_not_replace_addressed_authority`. The WGPU tests are `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔲️shell-windows/🧪️tests/🦀️.rs`, nested as `tests` in `semio-renderer-wgpu-shell-windows`. Their new cases are `tests::focus_history_tracks_live_program_instances` and `tests::spawned_window_projection_tracks_live_dock_and_close`.

The registered file routes, once the exact candidate has been safely admitted, are:

```sh
repo test-file --json -- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/🎟️capture/🧪️tests/🦀️.rs
repo test-file --json -- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔲️shell-windows/🧪️tests/🦀️.rs
```

These file selections are mapped by `testFileCargoSelectionV1` in `🏗️build/🔬️test-file/🧭️runner/🟦️.ts:331–345` to their owning package and `--lib`, without a per-test name filter. The route evidence here is source and module inspection; a `repo test-file --dry-run` query did not return promptly and was stopped, so this is not an observed successful runtime plan. File routing reads live or selected source, not a draft patch: first use a genuine accepted source stage or cut containing both postimages and dependencies. For targeted stage compilation the repository Cargo ingress accepts `repo stage cargo <stage> --store=shared --configuration=prototype -- test --manifest-path <owner-manifest> -p <package> --lib <fully-qualified-test> -- --exact`, with the exact owner manifest under each package’s `📦️packages/🦀️rust/Cargo.toml`. Run one named case per invocation and require the exact test name, `running 1 test`, success and source-bound receipt; do not treat zero selected tests as success. The registered full file route and a targeted stage command establish different evidence.

At inspection the funded draft SHA-256 was `874a1d80875eb77f7863fa8ce163cb030f59faddcc7c78e41dbc247b0377d42b`, changed since the earlier source review; WGPU close draft SHA-256 was `f215c99dd738579eecbee4d443d642a27d791c62c9452e7b5bbe1724d250cbf7`. These are inputs, not executed receipts. No duplicate test or build was started.

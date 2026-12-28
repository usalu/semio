# Native WGPU interaction placement

The WGPU renderer previously rendered the guest’s idle catalogue list as a retained Search body. Its independent keyboard completion and suggestion handler consumed the same unfiltered guest options. A running tool’s field occupied that same folded, top-center Search pane.

Scope comes from the mounted app’s existing `window_catalogue` declaration. Idle Search now uses window-scoped declared commands and filters names already represented by catalogue interactions. Its text draft is host-owned. Its retained field keeps the idle repeat action and carries no guest change, submit or abort action. Ordinary command picks revalidate their original window and use the existing command execution or argument-panel path. Actions continues to advertise the application’s existing catalogue.

A running interaction’s field is painted above the bottom-center window controls with the current guest step as both a visible heading and the field’s accessible name. The active value surface is available even when idle Search was folded. Native retained event addresses do not change, so the existing key routing handles numeric input, submission, Escape, keyed options, and application shortcuts. The Search fold setting remains per window and resumes when the interaction ends.

The native implementation sources idle rows from the declared command registry. Its global command palette and ordinary non-catalogue window Search paths retain their existing placement and routing.

## Verification

- The shared React `window-catalogue-input.json` is read by the new native regression `catalogue_windows_separate_idle_commands_from_running_value_input`. The test exercises the mounted window’s app scope, declared Save and overlapping Line, active option identity and field event bindings. Its assertions cover the Search chip and the running field’s accessible context.
- The independent React projection and gesture-order tests passed **11/11**, including the two shared catalogue input cases. Repo run `20261228T021844325Z-23168-rx0gxz`.
- Locked offline package metadata passed for `semio-renderer-wgpu-shell-tests-windows-2` in repo run `20261228T021844368Z-23169-a8e3oo`.
- The native test and physical WGPU draw/pick checks are pending. The host was at the soft disk waterline with seven Cargo jobs in admission and an active CAD release build. I did not enqueue a competing native compilation.

The focused native regression runs through the declared package below with no release or Pages writes.

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked   --manifest-path './🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌆️shell-tests-windows-2/📦️packages/🦀️rust/Cargo.toml'   -p semio-renderer-wgpu-shell-tests-windows-2 --lib catalogue_windows_separate_idle_commands_from_running_value_input
```

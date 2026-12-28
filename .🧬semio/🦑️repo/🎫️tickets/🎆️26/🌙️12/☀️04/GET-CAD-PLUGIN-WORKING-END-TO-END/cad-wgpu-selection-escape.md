# WGPU World3d Escape selection

The native shell handled World3d relocate and running gesture cancellation, and had typed retained selection cancellation for Paint2d. It did not clear an idle World3d selection when the world owned keyboard focus.

The added route requires the exact focused retained World3d target, its live generation and its active window instance. Existing focused editors, layer dismissal, menu, gesture cancellation and keyboard panel navigation precede it. An idle selection now dispatches the application's existing `clearSelection` verb for a bound domain, or the renderer's existing `worldPick` verb with null ID and replace for an unbound viewport. It uses the normal window-scoped action funnel. A passive viewport, modified chord, engaged tool, cycling interaction, other active utility or empty selection leaves the key to its usual route. Passive and cycling state are retained from the existing typed scene JSON fields.

The native regression `idle_world_selection_escape_matches_the_renderer_fixture` consumes the existing language-neutral World3dHost `selection-escape.json` and asserts route identity and the unbound replacement payload. Locked metadata for `semio-renderer-wgpu-shell-keys` passed in `20261228T025112779Z-13782-ljr9db`. Native compilation and execution remain pending because the exact CAD release is using the host admission path. The independently qualified exact React package was reported as passing by the release owner. An additional live React Escape component attempt `20261228T025111125Z-13781-f2wtia` stopped during import resolution on the missing `📐️picture-limit/📄️header/🟦️.ts` before an assertion.

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked   --manifest-path './🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️shell-keys/📦️packages/🦀️rust/Cargo.toml'   -p semio-renderer-wgpu-shell-keys --lib idle_world_selection_escape_matches_the_renderer_fixture
```

Source digests at handoff

- `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🦀️.rs` `f054f0d8b77c26858545e968b34525b06eb594e3a9b263dd92f7e1d2559086bc`
- `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🎞️scene-bridge/🦀️.rs` `467ec9e202de6829d112775b9aa9246a249499d1ee8b1d116cba4b366c437ba3`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` `2f2cf2ed816b9a49046496a997482a820638d8f1d0bcd0d509b4128bc8ff7460`


The image-header import was subsequently restored. The live React test passed all eight selected Escape cases through the declared Vitest config in `20261228T025423664Z-23167-mopjgq`. See [Picture limit header reader](cad-picture-header.md).

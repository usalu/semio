# Renderer fixture recovery

Restored the eight missing directly imported renderer fixture paths create-only. Seven came from g1-m02, while the rig fixture matched g1-m01 and g1-server. The second peer g1-m21 independently matched several g1-m02 files; its windows fixture and g1-m03 Workshop fixture differ, so the selected fixtures were validated against current consumers rather than merged.

- `g1-m01:🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧫️fixtures/🎞️rig.json`: `e1a8873b21d47a73ae703c739508603289ce4c9e2b46978b1119351126ed5c5d`
- `g1-m02:🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/controls.json`: `b26bfd82ec32b4db929235fc1fb7ee9a6702927b1e6e8b58d8a8bc06a20e9b3c`
- `g1-m02:🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/meta.json`: `7a468b67d8db2c0e7b79397a8304ea78b035b42f83fe1b4fbb71583829bbf0a8`
- `g1-m02:🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/windows.json`: `8ca0186b6dbb15b1e154c5fe20822db4720668abc1fcdff642d61195c22ab628`
- `g1-m02:🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/case.json`: `f6f64cc7ed4e48724c153aee5f2465fdb446cd75f31906fbf0d8339e65dd6340`
- `g1-m02:🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/ownership.json`: `6c0fde6ee232a329d9474393305c95e1cc75749bfc4021d64a146722b3481f3e`
- `g1-m02:🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🧪️tests/🧫️fixtures/window-search.json`: `99cacb4c079f4bb43ecdf416d8f8711f5c67ab42d3eef0376e83fd2db1a7b3ab`
- `g1-m02:🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️contributions-push/workshop-wire.json`: `896da5db08e0cfe2b679de7f6bca43d86adcce5feafc5f26800be7088b1360f3`

Component-preview: five passing tests and 89 assertions using Three.js, receipt `20261227T073217431Z-66713-tguvcr`. Rig: seven passing tests and 86 assertions using Three.js, receipt `20261227T073316971Z-69034-0waj82`. Four Vitest suites passed 103 tests after the contributions test was corrected to call and parse the production `encodeAppCommandInvocation` wire; receipt `20261227T074032886Z-86673-diznfk` exited 1 only because the Bun-only rig test was intentionally included in the mixed runner. The rig passed separately as above.

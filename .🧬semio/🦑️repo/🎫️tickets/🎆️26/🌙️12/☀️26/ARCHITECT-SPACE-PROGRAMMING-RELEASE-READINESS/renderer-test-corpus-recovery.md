# Renderer test corpus restoration

The relative-import scan found 13 missing neutral renderer test resources during Play graph recovery. The table records the authored versions restored. Each was parsed as JSON and verified against the peer's full SHA-256 before exclusive creation. The two author-choice files had competing versions. The current test owner hashes exactly to the g1-m21 test owner (SHA-256 `ea91a6af018336eb02612611a9f4026bd00791a24d5e0569b40c3aa4764c7892`) so both cases were recovered from that same peer.

| Fixture path | Peer | SHA-256 |
| --- | --- | --- |
| `🧑‍🎨engine/🧪️tests/🎛️editor-controls/controls.json` | g1-m21 | `b26bfd82ec32b4db929235fc1fb7ee9a6702927b1e6e8b58d8a8bc06a20e9b3c` |
| `🧑‍🎨engine/🧪️tests/🎛️editor-controls/ownership.json` | g1-m21 | `6c0fde6ee232a329d9474393305c95e1cc75749bfc4021d64a146722b3481f3e` |
| `🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.json` | g1-m21 | `3422cc841af266fafea8b9e179bbdfc0e2e56acca33bc85858ca4860fcddabe9` |
| `🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🧪️tests/🙋️author-choice/ownership.json` | g1-m21 | `b17b9d986ea0e736a00808dec6590fde40187bb9c3f4685b148fe13b862a8388` |
| `🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🧪️tests/🙋️author-choice/release.json` | g1-m21 | `e00904dbf7fed495c1d19240d1d1ea8dcb5ab5a50d27d99173919d5fbdadbb87` |
| `🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/meta.json` | g1-m21 | `7a468b67d8db2c0e7b79397a8304ea78b035b42f83fe1b4fbb71583829bbf0a8` |
| `🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/windows.json` | g1-m21 | `8ca0186b6dbb15b1e154c5fe20822db4720668abc1fcdff642d61195c22ab628` |
| `🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🧪️tests/🧫️fixtures/window-search.json` | g1-m21 | `99cacb4c079f4bb43ecdf416d8f8711f5c67ab42d3eef0376e83fd2db1a7b3ab` |
| `🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload-progress.cases.json` | g1-m11 | `28f96ca3e40d26435b3a118804055c5f20dbae194a535fa77397d959731011bf` |
| `🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/case.json` | g1-m11 | `f6f64cc7ed4e48724c153aee5f2465fdb446cd75f31906fbf0d8339e65dd6340` |
| `🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-suppression.cases.json` | g1-m11 | `2c950e645aee69e6c0433452d1c24b4d56c19fef55177a4dbe5e07e94dcc87c9` |
| `🧑‍🎨engine/🧪️tests/🧩️contributions-push/workshop-wire.json` | g1-m03 | `896da5db08e0cfe2b679de7f6bca43d86adcce5feafc5f26800be7088b1360f3` |
| `🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧫️fixtures/🎞️rig.json` | g1-m10 | `e1a8873b21d47a73ae703c739508603289ce4c9e2b46978b1119351126ed5c5d` |

Write receipts `20261227T062925215Z-51123-g8wlcp`, `20261227T063033213Z-61697-ytwgzz`, and `20261227T063101577Z-66427-ltmp7x`. The two focused author-choice and component-preview test files are tracked as `20261227T063040953Z-63204-35168u`. Restoring a fixture does not establish a passing browser preview.

The canonical UI graph next refused the WindowChrome scroll-seam fixture (`20261227T062738089Z-36774-0vy066`). Its exact g1-m21 JSON was verified and installed exclusively (`20261227T064015592Z-62903-o99ob1`, SHA-256 `4446960ef0af2aef4f8badbe9b63d10822ac8a15cd402fb1273071e85f37a322`). The related shared-border-padding layout fixture was also restored from g1-m21 (`20261227T064024614Z-64421-8i2o4z`). The two row-action-sweep files landed concurrently from g1-m10 and were left in place after digest verification (`20261227T064250230Z-91345-5zxwjy`). A new scan found no missing static relative imports across 962 UI, 943 plugin, and 87 source-closure TS sources (`20261227T064931444Z-76434-ahokbw`). Earlier renderer/dev/Play counts were also zero (`20261227T063153306Z-74684-yc3efq`).

The official author-choice and component-preview test files did not start because repo tooling publication could not obtain the requested host grant within 300 seconds (`20261227T063040953Z-63204-35168u`). Neither test is recorded as passing on this run.

A parser-backed import scan also found newly missing ContextMenu ownership and viewport vectors and WGPU reload-suppression vectors. Exact peer bytes were checked and exclusively restored (`20261227T070356850Z-39756-lbq8lm`, `20261227T070621796Z-69851-hmr7mj`).

- `ownership.json` from g1-m21, SHA-256 `e7882a1a5b8b48b8a08677f6c055b9f61853ab71cba7872e052f7fa9963b42c7`.
- `viewport.json` from g1-m21, SHA-256 `10e300e1c2d43806fe37014fab77693255fbed1643a29da8d740547f8d00c289`.
- `plugin-reload-suppression.cases.json` from g1-m11, SHA-256 `4eaa837bd3e1f98d87b18e208939b3308fd624e5b90fe4ce10f3d882867fcc53`.

The six-root parser scan found zero missing literal relative dependencies in scanned runtime and test sources (`20261227T070630209Z-71205-evolsa`). Its earlier output also distinguished a declaration-only parse and classic JSX fallback warnings from missing imports. The production ContextMenu submenu key now precedes the shared-border spread, which has no key member. Bun and the independent TypeScript JSX compiler verify the automatic runtime and real border import (`20261227T070734212Z-84299-mkscc8`). The focused WindowChrome test process was cancelled to release local resources during the preview and release queues (`20261227T065345401Z-35954-cnioiu`).

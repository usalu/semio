# Renderer fixture recovery

The renderer test audit run 20261228T033917005Z-53397-4pwn06 reported five missing JSON fixtures. Read-only fleet mesh reads from g1-m01 and g1-m02 returned identical SHA-256 digests and bytes for each. The g1-m03 gate refused all reads, which does not establish whether the files exist there. The g1-m01 bytes were restored with exclusive file creation and validated against their digests and JSON parsing.

| Renderer engine relative path | SHA-256 |
| --- | --- |
| 🧪️tests/🎯️requested-utility/programs.json | `c403f3568d56c20d8db39d4d02fb2608e3df30ae7210662c0f5476973289a9f4` |
| 🧪️tests/📂️picked-file-opening/busy.json | `8271ed04cc3d5699cba435f403ed4dcee9e11fab15f1a0f5f6d24e0673d2748d` |
| 🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/selections.json | `00e1742fc94953f17670281e73f0ef338a2dae29e7d7ef573195e196b3e8cedd` |
| 🧱️elements/🏛️ShellHost/🗃️browser-documents/🧪️tests/reopening.json | `c004848278f0b4310482d3b62f3b4dd01ab2d5a8d3e6b03daebaa6e87d26624a` |
| 🧱️elements/🏛️ShellHost/🗃️browser-documents/🧪️tests/followers.json | `dccef1c6630a40ce191ab36fe839699f50f8cfc1278893543b831d0995233001` |

The focused test-file dry run routed requested-utility and picked-file-opening to Vitest, and component-preview and browser-documents to Bun. The focused run was stopped before a result to prioritize the canonical release run 20261228T034255051Z-69026-u1zpvu; no focused test result is claimed.

# Native MCP Metadata Overlay

`check-mcp-overlay.py` resolves retained Cargo fingerprint dependencies, checks the selected HTTP transport's `rustc -Z ls=root` dependency identities, and rebuilds crates downstream of wire sequentially with `rustc --emit metadata -Zthreads=1` into `🗑️generated/native-mcp-overlay`. It does not invoke Cargo, generate executable code, alter retained artifacts, or use stubs. The native HTTP seed `76d88b979faa736f` reaches 17 wire-dependent crates: wire, bridge, consent, routing, dispatch, hub-remote, schema, capabilities, catalog, shell-channel, port, plugin-runtime, compiled-components, frame-projection, workspace, server, and HTTP transport. The exact graph varies with the selected retained seed.

The retained files are not a coherent snapshot despite matching filename suffixes:

| HTTP seed | Retained dependency mismatch | Result |
| --- | --- | --- |
| `76d88b979faa736f` | `dsl_derive-751d50d427fc3054` requires crate hash `c681f90ffbcd8ed2091ae88f191e1548`; its retained dylib reports `6822ae451730f036708afcdb4937504e`. | Rustc rejects the proc macro and reports E0463 loading `semio_os_mcp_foundation` while checking wire. |
| `e8db66f157fcdb0b` | `semio_framework_value-2542e96ebb1d99be` requires `6a933bd30731a520d01176370977bb28`; both retained metadata and library report `7675af8e1990a6b942f9b008362dafcc`. | Rustc rejects the value artifact and reports E0463 loading foundation while checking wire. |
| `e7c729f6cadde067` | Its wire fingerprint record is empty; its `dsl_derive-751d50d427fc3054` requires `067aa22212925fc80e532aa4802bcbf5`, also different from the retained dylib. | The fingerprint graph cannot be resolved and the required proc macro identity is unavailable. |

`rustc -Z ls=root` provides both the suffix and the compiler crate hash; a matching filename alone does not establish a matching artifact. The separate earlier native wire check against snapshot `196a0354dc12cd94` passed, but no retained HTTP seed uses that same wire generation. Replacing it across the HTTP chain while retaining old transitive users would create incompatible crate identities. Reconstructing the missing compiler artifacts, including a proc-macro dylib, is outside the authorized metadata-only work while BIM is live.

The current HTTP transport and server changes therefore remain without a coherent native metadata check. No source mistake was inferred from these E0463 failures. Once a complete matching snapshot exists, run the ticket checker and then the actual focused tests; the independent wire check and parser checks do not substitute for those tests.

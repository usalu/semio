# Native Semio receipt routing repair

The current source catalogue advertises the exact receipt arguments for `cache_status`. The current Rust task-cache selector had reverted to a one-argument API while both CLI callers pass an inherited build-tool setting. It also read the task length from a definition absent from the authored Semio schema. The absent definition caused the selector to decline even explicitly selected Semio receipts.

[The native task-cache owner](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/🎬️tasks/🦀️.rs) now reads the task limit from the closed `ActionReceiptRequest` definition. The owner accepts an inherited Semio selection only for an exact JSON receipt. An explicit tool still takes precedence, and usage reporting still requires explicit Semio selection. The same selection path applies in the normal command ingress and the subsequent read.

[The neutral task-status fixture](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/🎬️tasks/🧪️tests/🔣️.json) checks both explicit and inherited routing, separate and inline argument boundaries, non-ASCII task preservation, and both sides of the 1,024-scalar task limit. The receipt payload cases continue to use the existing shared Semio fixtures.

| Evidence | Repo run |
| --- | --- |
| Pinned Rust archive-linked proof of the current production selector and receipt decoder, both focused tests passed | `20261217T035920965Z-29374-bmam9h` |
| [Independent Ajv and SHA-256 oracle](native-mcp-receipt-selector-oracle.cjs), four task limit cases and thirteen receipt payload cases passed | `20261217T040041040Z-31060-83h7me` |

The Rust proof reused authenticated retained dependency archives and covered the actual selector implementation. The active MCP connection still advertises its older `cache_status` fields without `action_key` and `task`. Public stdio qualification with those fields requires an installed generation carrying the current source catalogue and selector. The focused run neither changed the installed generation nor opened a Products store.

# Native Graph Admission Diagnostics

The installed current-graph path previously collapsed distinct admission failures into `Admission`. Its terminal message suggested retrying under lower pressure or sealing a graph, even when the binary and checkout disagreed on the storage declaration. A fresh seal cannot repair that contract mismatch.

The source-native current route now carries a closed reason for lost capacity authority, an unverified graph reader contract, an unavailable language, unreadable storage declarations, changed storage declarations, and unsupported backend selection. It reports an English and German diagnostic with the stable reason code when the current query has no other reader. The same bytes are copied into the run record. A registered report fallback keeps its existing ownership, and cancellation exits 130 without a diagnostic. The profile keeps the refusal code even for a fallback. The code is currently carried in stderr and profiling, and the MCP JSON result envelope has no separate graph admission field.

The storage classifier preserves physical verification and byte equality against the embedded declaration. A stable size or content mismatch has a distinct outcome from a missing or non-file declaration. Its diagnostic does not echo filesystem input paths, backend values, or raw errors. The contract mismatch directs users to a Repo generation built for this checkout.

## Verification

- Red `20261217T070836456Z-88648-ulm7g8` reproduced six setup outcomes that collapsed into generic admission failure.
- Green `20261217T070953633Z-89657-2nfztx` matched eight physical fixture outcomes in current Rust and SQLite, including changed, missing and oversized declarations, an unavailable backend, and cancellation. The test compiled the current Workspace observer and shared storage selector under a 384 MB reservation.
- Storage selection regression `20261217T070953633Z-89658-7oxgsf` matched all 13 OS and environment vectors, passed all four shared selector tests, and type-checked the Workspace observer for Windows and Linux.
- Scoped diff check `20261217T071145436Z-91158-crhynt` passed.
- Final `20261217T071223359Z-91674-4zu7cy` reran all eight storage cases and seven CLI decisions against the exact admission block. It verified that the terminal reason reached both stderr and the run record, the report fallback emitted no terminal error, and cancellation returned 130. The CLI probe supplied fixture ports for language, capacity and profiling.

The public installed graph still requires a generation built against the new contracts. No live graph was sealed, no installer was started for this change, and no new binary was activated. The fleet cache's read-only status at 07:11 UTC continued to report HTTP 503 on all three probes, so there was no new worker dispatch.

[Storage and CLI proof input](graph-storage-admission-probe.py) · [Installed graph evidence](native-graph-serving-heads.md)

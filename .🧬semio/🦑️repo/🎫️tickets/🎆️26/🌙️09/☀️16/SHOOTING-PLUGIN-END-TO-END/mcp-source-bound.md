# 🧱️ MCP plugin runtime over its source bound

State 2026-12-22 16:10: **split applied, bound holds, Rust NOT compiled.**

## Cause
`semio-os-mcp-plugin-runtime` includes its sources by `#[path]` from `🏠️workspace/`. Before: lib 267439 bytes / 21 files / 3813 lines; lib-test 301690 / 27 / 4450 (bounds 262144 / 32 / 4000).

## Split
| Responsibility | New crate | Sources |
| --- | --- | --- |
| Guest document codec routes and their sqlite law | `semio-os-mcp-guest-document-codec` | `🏠️workspace/🗂️guest-document-codec/`, `🏠️workspace/🪶️sqlite/🧪️tests/guest-input-slot.rs` |
| Paid folder pair history (no consumer yet) | `semio-os-mcp-folder-pair` | `🏠️workspace/📨️plugin-artifact-channel/📖️folder-pair/` |

- Hub agent presence and socket reactor left the codec file: `🏠️workspace/🤖️hub-agent-session/🦀️.rs`.
- `DOCUMENT_BACKBONE_BINDING_GENERATION` is now in the channel's documents and backbone module.
- `shared_compiled_component` is now in `semio-os-mcp-compiled-components`.
- `read_applied` now takes `GuestRelayOperationCaps` and `GuestRelayOperationRequest` instead of `(host, policy)`.
- The runtime re-exports the codec as `guest_document_codec`.

## After
| Crate | lib bytes / lines | lib-test bytes / lines |
| --- | --- | --- |
| plugin-runtime | 194936 / 2872 | 211304 / 3307 |
| guest-document-codec | 36210 / 445 | 49693 / 535 |
| folder-pair | 36023 / 497 | 40372 / 610 |
| compiled-components | 34147 / 620 | 51446 / 960 |

## Verified
- `repo --language=en limits <manifests> <locks>`: 0 over.
- `bun test` of the two new and the existing crate boundary laws and the sqlite law: 11 pass, exit 0 (run with the launcher bun; `repo test-file` exited 75, no capacity).
- `bun test` of the Cargo profile laws: 52 pass, exit 0.

## Not verified: nothing compiled
`repo cargo -- check` of all four crates:
1. First run exit 101: `semio-os-mcp-wire` declares `🖥️ui/📄️paged-result/🦀️.rs`, which does not exist (another worker's unfinished paging), and `semio-plugin-window-transient` failed mid-edit (constants exist since 15:25).
2. `repo stage cargo` with an overlay stub for `paged-result`, and two later `repo cargo` runs of `folder-pair`: exit 1 / 2, the `assets-build` generator refuses with `external 🔣️shortcodes.json catalog is stale`.

So `breach process.source.boundary-exceeded` is gone for the runtime, but the gateway still cannot be built.

## Replica reverted the work once
`repo replica run --handover` started 15:23:37; between 15:24 and 15:28 every edited tracked file returned to its old content (new files stayed). Re-applied with `mcp-bound-split.py` and `mcp-bound-locks.ts`; both are idempotent (`rewrote 0 files` means intact). Blocker `g1-m17-310` confirmed.

## Found, not changed
- `semio-os-mcp` (gateway) lib-test is over its bound: 307744 bytes, 4522 lines. Lib and bin are under.
- `semio-os-mcp-workspace` lib-test is at 236027 bytes (90 %).
- The Cargo profile selector list is at its cap of 256, so `folder-pair` has no optimisation override.

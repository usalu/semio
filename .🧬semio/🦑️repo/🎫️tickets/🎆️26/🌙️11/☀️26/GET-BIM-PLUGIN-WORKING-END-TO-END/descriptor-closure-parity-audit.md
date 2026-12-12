# Descriptor Closure Parity Audit

Run `20261210T022716802Z-90474-uqbamk` captured cut `1ace066bbeda8c437c51aaa94c5fd7272b9bc51a77656e4268f1bed890c947fa`, with 512 source-admission units. The initial local-manifest association found 361 distinct first-party package entry directories. A broader framework scan read 12,131 Rust paths because package roots can refer to sources through external path modules; the known actor provider defect appeared only in that broader scan. This scan is a bounded heuristic, not a proof of complete Rust macro expansion, cfg selection, or exact file membership of every unit.

The following four production matches are supported by explicit derive/parser paths and admitted package ownership. Source paths and flags are in the staged patches:

| Admitted package | Type | Missing value settings |
| --- | --- | --- |
| `semio-framework-manifest-arg-schema` | `StagedFormCensus` | `rename_all="camelCase"` |
| `semio-os-spr` | `AppDocumentIdentity` | `rename_all="camelCase"`, `deny_unknown_fields` |
| `semio-ui-scene-plane` | `Paint2dSelectionCancellation` | `deny_unknown_fields` |
| `semio-framework-tool-run` | `ToolRunPayloadUpdate` | `tag="kind"`, `rename_all="camelCase"`, `rename_all_fields="camelCase"`, `deny_unknown_fields` |

The first three are staged in `descriptor-parity-staged.patch` by exact-hash generator `stage-descriptor-parity.py` (managed run `20261210T025522103Z-62078-qb8su3`). The fourth is staged in `tool-run-parity-staged.patch` by `stage-tool-run-parity.py` (run `20261210T025630614Z-66374-tronsv`). The latter retains its field-level `#[serde(rename="final")]`; its only checked derive is retirement, and no new field codec was introduced. These generator runs check custody and matching edits, not compiler or runtime behavior.

The macro `parse_serde_container` iterates all Serde attributes and `parse_value_meta` iterates all value attributes. Therefore initial multiple-attribute candidates `PeerMark`, `OwnPresence`, and `PresenceUpdate` already agree and are excluded. The macro also explicitly exempts unsupported `rename_all` cases: its `apply_case` has no `SCREAMING_SNAKE_CASE` arm, so those broad-scan MCP enum candidates are not this parity failure. Several broad-only test fixture and product candidates have no established descriptor membership; they are not claimed as closure failures. The two provider reply failures are assigned separately and intentionally excluded from these patches.

No live source edits, builds, or actual macro expansion tests were performed. Before claiming closure completeness, resolve all actual admitted source file claims including cross-directory `#[path]` modules and evaluate cfg and generated source under the captured compiler invocation.

The four staged policy vectors were also independently compared as SQLite JSON in `descriptor-parity-oracle.py`, managed run `20261210T025730606Z-70398-c3tyro` (4/4). This checks declared policy values only; it is not a Rust macro or product runtime test.

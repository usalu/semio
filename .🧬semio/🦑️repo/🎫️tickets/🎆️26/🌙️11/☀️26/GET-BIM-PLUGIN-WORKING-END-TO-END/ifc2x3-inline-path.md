# Inline Part21 value path

The isolated `🗑️generated/ifc2x3-inline-path` stage is based on `zam-provider-point` inventory `f13eacc68a7cdf7927beedcabf91e25585253736ccf530015f23ffcc4f663fde`; stage inventory SHA-256 `ea02e6ebec658b6049a9e0ac9fa57c1bb88ffc7c17c1ea45ea7cae6c8101d27f`.

The existing Stdio Part21 values module gains a fixed-capacity `Part21ValuePath<N>`. It owns only depth and indices, reborrows the original list or typed argument tree on each turn, and refuses pushes beyond the compile-time bound. The actual IFC2X3 frontier now uses this same inline path for value navigation instead of its private duplicate stack. It retains existing provider validation and source custody. This is a path constituent, not the full inline provider frontier, mounted route, source-effect allocation or output authorization.

| Stage file | Before SHA-256 | After SHA-256 |
| --- | --- | --- |
| `📐️part21/🔢️values/🦀️.rs` | `45f2cc20b29a51d482a07cfba5cae5ec04958451963d5ba86b6c91347406b60e` | `b4fdb387b78ad5424a110d538c9a9e43e4cd0af30712ef8ccbf78896ff5512fb` |
| `ifc/2x3/base/🚪️io/⚖️boundary/🦀️.rs` | `9fc1d4f368a9c6126803688b8a4a7f935801f4a22ebd08a6c8cd56c60560d898` | `d73977b8ddb913000d62608636f0ebc82b4b8c267eea5bea9704fda2f68b60c9` |

The Rust test exercises nested typed/list reborrow, bounded depth and return to empty state; it has not been compiled or run. Tree-sitter parsing with positive/negative controls reported no syntax errors for both files (run `20261212T081216643Z-36519-9g93n3`), not type checking. The language-neutral fixture `ifc2x3-inline-path.json` and independent IfcOpenShell oracle are authored; this run's oracle attempt was cancelled while waiting for capacity (`20261212T081236806Z-36938-9pptva`). The earlier `ifc2x3-frontier-oracle.py` already independently decoded the identical IFC2X3 polyline with references; see `ifc2x3-partial-frontier.md`. This does not execute the new Rust path. No Cargo build and no live source edit were performed.

The remaining extraction must place the complete schema-neutral traversal state in the common STEP owner and configure IFC2X3 plain header/work/lexical policy without duplicating ordinary validator rules. The provider frame, graph move, app fallback, source funding and controlled retirement are still outstanding; see `ifc2x3-provider-app-custody-audit.md`.

# Borrowed Pack cursor source recovery

The managed GIS retry reported a missing `📽️source-turn.rs`; the independent scan also identified missing `📥️body.rs` and two test modules. Identical bytes from g1-m01, g1-m15 and g1-m21 were independently decoded and SHA-256 verified before exclusive creation. Existing files were not overwritten.

| Cursor path | Bytes | SHA-256 |
| --- | ---: | --- |
| `📽️source-turn.rs` | 5793 | `cc6b00e5a83d86c5718b2e7715ae8742d885e5c294bb2f187b644c7e5bd70f35` |
| `📥️body.rs` | 10808 | `2f6cdd70688cb9dd2e9cec34c6de5f19ea9f36a280584fc2174f841daac6fde6` |
| `🧪️tests/💸️funded.rs` | 9350 | `5a0b54e38e2a1689353723f99686f3dd6085a286dc16ced96bb14fd1c60fc59e` |
| `🧪️tests/funded-chunk.rs` | 3405 | `b1a7e75ae67f868ca5721ac0a627922b8bcadf0771d9a0260760d19603ee20d0` |

The source-turn enums and all four funded source methods are named by the live cursor; the body module supplies both methods named by the cursor. The four restored files have no nested `mod` declarations, `#[path]` attributes or `include!` calls. This is a structural check only; no Rust compilation was run and the held snapshot was not modified.

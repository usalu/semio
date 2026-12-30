# UI table source recovery

Restored exact g1-m11 source and companion fixtures after verifying current owners and related callers:

- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🦀️.rs`, SHA-256 `0b3b29f6c1c5a95dd62ba63a1c2cfb34a6116756a5d3e19b20988ffa24c974ce`.
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🧪️tests/🧫️fixtures/table-cell-pick.json`, SHA-256 `47b69cd5147e5eab8cdc20ef20a6e81280d2565f1c42d1d0469acaf525fd61f3`.
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/table-reveal.rs`, SHA-256 `48f27c5c5ccb867e6ab1a0e36b58f3de007812cbfe58056bedc5b9ae2d07e5c2`.
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/table-reveal.json`, SHA-256 `861e7c2dff8be694c3567bb507993b2969f9bc046c8ab3200f0f825728623c93`.

The m11 contract owner, Shell tree-windows producer and plugin tree-window receiver matched current callers. A different m02 variant used a column-specific framing prefix; m11's window framing accommodates the live producer's row and column requests and adds strict length decoding. The two fixtures were fetched only after verifying their parent source hashes. Peer state changed during the initial survey, so the hashes above are from the verified actual recovery.

Actual `readRustSourceClosureV1` normalized cfg(test) checks for WASI p2 and Darwin on both owners passed: 80 records, zero failures, run `20261227T054626398Z-97625-kr5ouf`. The preceding pass found both embedded fixture inputs missing; it did not compile or execute Rust tests. Inputs for reproduction are `normalized-source-check.ts` and `table-source-check.json`. No Cargo build was started.

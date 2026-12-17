# Dashboard keyboard prefix deadline

The dashboard terminal handles the next input batch before its periodic prefix expiration. The key handler previously accepted an armed chord even when the key arrived at or after the configured three-second deadline. For example, a later `h` could open Overview instead of reaching a focused task session. The key handler now checks the same expiration rule before routing a key. Idle expiration continues to clear the hint when no key arrives.

The language-neutral fixture covers an immediate continuation, the deadline, and a late continuation. The mounted headless test exercises both Overview and literal terminal input. An independent SQLite statement reproduced all three fixture routes. The pre-edit source-order probe showed the late continuation taking the armed route in each expired case. No dashboard process or Cargo build was started.

Source-order runs: red 20261217T045630411Z-85568-nyomm3 and green 20261217T045739114Z-86444-k996bu. The mounted Rust test remains unrun because no matching terminal build archive was available and the host was already serving other build work.

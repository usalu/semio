# Fresh Direct Binding Reversion

Installer run `20261220T122810420Z-34297-4gbh50` captured cut `f0ea2743603e` and failed source admission because `script-runtime/🦀️.rs` declared missing local `fresh_direct`. That file was byte-identical to the live file at inspection, SHA-256 `7cfda11c6c722dec81d98c55a7805468110fb12e0d969c40e5b605062f8b14a6`. Earlier successful source-admission cut `5e350019c858` uses the graph crate's public `fresh_direct::{attempt,words}` directly.

Restored only that binding in the live file: removed the dangling module declaration and qualified both calls. The graph crate exports the module and both functions, and the CLI manifest declares the graph crate. Live file SHA-256 after repair: `fd40ee0ffc9409326b7b489ab1a11fbed5154984a12454d5ba844d1688b41243`. Other live bytes were preserved; no held cut was changed.

Both prior booking repairs remain present: command call uses `parent_booking_observer` (file SHA-256 `6e981ffd023dd6eb35bcf2e28b3bdf12c25956b505bcc7e34fa9b03df53654cf`); retained release call uses the same method (SHA-256 `8e01351fc4c473f3e20c781b1d7dfdfc99045ba0dfbb9e6d9598172ef0da35b4`). This is static verification; no native compilation was started.

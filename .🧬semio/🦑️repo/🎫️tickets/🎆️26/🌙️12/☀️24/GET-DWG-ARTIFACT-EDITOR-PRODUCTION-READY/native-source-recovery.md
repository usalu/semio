# Native source recovery

The 969d8ba71221 descriptor cut lacked `👷️job/📨️emission/🏛️host/🧩️structured/🦀️.rs`. The g1-m08 peer provided that file and five child modules; its parent host SHA-256 `e10b32b73feec95b405aca74d0fdabe1488951c7d6f0f68139d9ceb9cdfca59a` matched the live parent exactly. All six missing files were restored after claim, guarded by the parent digest and exclusive creation, and checked against peer SHA-256. The peer host Cargo.toml differed from live only by the persistent-list dependency; that exact line was restored. The DWG Cargo.lock already contained the persistent package and its host dependency edge was added.

The owner source traversal now completes for host configuration: 7 files, 75,911 bytes, 894 active lines; with `testkit`, 8 files, 81,313 bytes, 939 lines. Its reproducible input is `host-configuration-source-closure.ts`. This validates source discovery and size, not Rust compilation.

A second missing `🏪️store/⚙️engine/🔭️derived-replay/replay-census.rs` was restored from g1-m08 with peer SHA-256 `cefa19254e43bc82f5c7947bb04eb59e70f4389230a184bbe9064fd7b9ca8423`, after both the live parent and manifest matched the peer exactly. The source owner traversal with `feature=replay-census` completes with 7 files, 107,635 bytes and 737 active lines; its input is `derived-replay-source-closure.ts`.

The Cargo dependency owner documents that selected live lockfiles are refreshed before locked fetch; immutable snapshot locks are settled inside the captured snapshot rather than rewritten later. Other lockfiles containing this package may need their owner-managed refresh. No heavy compiler was started.

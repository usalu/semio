# Original Query Result Owner

Mounted `original_query_result` in the guest contract. It binds a job, operation and generation; receives only contiguous bounded pages; requires the exact source-close marker and matching accepted acknowledgement before taking one result; and decodes canonical absent, missing or exactly 32 BLAKE3 bytes. Cancellation hides its local buffer, while the caller remains responsible for retiring the guest output. No WIT was changed.

The language-neutral result fixture passed independent Ajv validation (six assertions). Rust tests cover fixture results, wrong operation identity, wrong offset, pending acknowledgement, running output, oversize output and single take. The focused native test is queued behind the shared capacity gate and is not yet a claimed pass. This owner is not yet wired to a live guest or Hub route.

The Rust module compiled in isolation against a minimal local actor-type stub matching the checked-in actor fields; this checks its syntax and types against the stub, not integration with the actual crate. The retained stub source is `query-result-actor-stub.rs`; generated binaries were removed. The full crate test remains queued under the shared Cargo capacity gate.

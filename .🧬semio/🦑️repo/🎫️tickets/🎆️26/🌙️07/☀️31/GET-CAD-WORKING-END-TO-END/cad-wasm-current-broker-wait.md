# Current Wasm Broker Wait

A read-only sample of live Cargo PID 44103 found the process alive and its Bun wrapper descendants waiting, with no Rust compiler descendant visible at that instant. The active `cad-fresh-after-disk-preflight.log` nevertheless records later compilation starts for `semio-framework-deflate` and `semio-framework-io-sqlite-model`; a flat artifact count alone does not establish a deadlock or failure.

The latest owned output identifies an admission bottleneck: `semio_framework_job_replacement` needs about 1,840 MiB and `semio_framework_async` about 1,944 MiB, against a 1,616 MiB grant. Each waited 60 seconds without holding a compile slot and requested growth of 224 and 328 MiB respectively. The scheduler reports insufficient memory behind the running graph-plan, CAD, and Stdio grants. Capacity reports critical warden state, warning memory pressure and negative spare. These are transient observed conditions, not a terminal verdict.

The recent log contained no source-readiness error or build terminal. No process, grant, cache or watcher was changed.

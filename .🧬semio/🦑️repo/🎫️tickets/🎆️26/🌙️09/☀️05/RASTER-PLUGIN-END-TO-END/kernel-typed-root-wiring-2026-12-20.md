# Kernel Typed Root Wiring

Native run `20261220T082258241Z-94761-qqvpgy` failed resolving `protocol::typed_root_retained` in the kernel. The current replication facade explicitly reexports the macro, whose authored owner is `replication/🎮️mutation/🧳️retained/🌳️typed-root`. Changed the kernel to import it directly from its existing `semio-framework-replication` dependency; the unrelated routed macro remains on its current path.

The existing typed-root Rust law invokes the macro on a toy root and compares lifted and plain retained operations. A lightweight Python `tomllib` check confirmed dependency, export and law wiring (repo run `20261220T092213667Z-52609-374txm`); it is not a Rust compile or execution of the law. The coordinated native build must verify compilation. No new compile was launched.

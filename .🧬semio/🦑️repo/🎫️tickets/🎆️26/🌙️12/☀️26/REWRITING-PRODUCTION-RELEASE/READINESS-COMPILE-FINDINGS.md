# Fleet readiness compile finding

The reported g1-m18 Cargo preflight E0432 for super::readiness::unanswered is stale relative to current source. The readiness crate manifest points its library at 🚦️ready/📐️observation/🦀️.rs, which exports pub fn unanswered at line 258. The dashboard fleet crate aliases this crate as readiness, and the worker module imports that symbol through the alias.

A read-only repo fleet mesh call g1-m18 read observed the readiness observation and dashboard fleet sources on g1-m18. Their SHA-256 hashes, respectively a7f6e915adc4001a16908f6967ad46c5651cf7173906c63690b0ee4469c46d8a and 4af32abca0376ef79b03fb02f3bba2a34e8686638d69acedb8daf8c7d55b360e, matched this worktree. No source modification was warranted. This is source evidence, not proof of a successful subsequent compilation.

The mesh restart-ready operation terminates the build-agent process tree and may disrupt active work; it was not invoked. Stage Cargo documentation says its inner repo cargo retains its complete output in the machine-local central runs folder.

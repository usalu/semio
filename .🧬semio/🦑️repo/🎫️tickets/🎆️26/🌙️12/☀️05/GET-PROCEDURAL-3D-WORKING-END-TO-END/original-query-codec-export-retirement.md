# Retire the immediate codec `query-original` export

Decision: delete the guest `codec.query-original` WIT export, the owned `semio_owned_query_original_v1` core export and the owned JSON types, instead of rewiring them. No shim for `plugin_artifact_query_original`.

Why not rewire to the job: the current query is a Source-bound retained job (`OriginalQueryFactory`, `admit_original_query_factory`), registered per plugin as `BoundedJobFactory` (layout: `layout.original-query`). It needs a host lease, the protected actor, the Source epoch and a paid close, supplied by the host through `GuestRelayOwnedQueryCall`. The immediate export carries none of that, so a guest export cannot start the job, and `Pending{job,operation,generation}` could never be produced by it. A thin runtime fn would resurrect the refusing stub. The WIT already had `pending`, so no WIT variant was missing; the whole function is obsolete.

Changes:
- macros wp4-reactor: removed both arms.
- schema codec.wit: removed `query-original` and its result types.
- schema persistent-local: removed `CodecOriginalQueryInput/Result`, test, `original-query.json` fixture.
- hub trusted-catalog: removed `guest-codec::query_original` (called the absent `codec_query_original_observed`); the unprotected fallback in `native-codec` now answers semantic absence (`Ok(None)`). The protected Layout identity keeps the job route.

Left (not mine): `ActorInputWire::QueryOriginal` variant, retained by a peer; hub `guest-codec/native-query.rs` still imports the absent `semio_plugin_host::OwnedOriginalQueryResult`, and the native-codec `codec.original_query` member looks stale. The job output decoder is `guest-contract/original-query-result.rs::decode`.

## Verification status

The component check (`semio-hub-procedural-component`, wasm32-wasip2; `CARGO_HOME` taken from the agentA cargo cache, since the default registry holds no crates) was blocked before it reached the macro. An unrelated live refactor broke `semio-framework-job-context-step` with E0432 (unresolved `semio_framework_job_context`, `_park`, `_capture`, ...) while a peer splits `🧵️job` (new `🪟️facade` and `🛬️owned`). Re-run the check once that lands.

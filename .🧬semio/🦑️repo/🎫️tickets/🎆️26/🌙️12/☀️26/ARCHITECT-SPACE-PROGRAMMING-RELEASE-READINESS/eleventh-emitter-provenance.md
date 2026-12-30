# Eleventh emitter provenance

Run 20261228T144514454Z-16484-xacz7m completed one emitter Cargo pass with 636 units (1055.331 s). Its phase report records one provenance observe (126.150 s), one seal (9.924 s), one retained snapshot (7.915 s), and one consume (214.441 s). The many per-file reading build records messages do not imply repeated Cargo builds.

The native-build owner writes and seals the provenance session, stages verified artifacts, closes and conditionally captures the completed snapshot, and finally discards the session. It can retry on concurrent edits, but this run reports one observation and one seal. The explicit descriptor-emitter-prerequisite completion says result built (output line 7822); subsequent source admission of semio-build-scheduler was observed. This is not completion of the Architect component, bundle, or browser gate. No build was launched.

## Reuse after failed Wasm pass

The canonical release emitter directory still contained its 5,159,904-byte executable, artifact marker and compilation index/receipt (20261228T153108151Z-4100-ufcpp3). The retained index identifies cut 6d5e8f4ef85e. Neither OriginalTypedCommandSource owner nor its runtime file appears by exact path in the retained index or compiler receipt string table. This is bounded evidence that their Rust-only edit was outside recorded host inputs, not an issued freshness verdict.

The owned prerequisite validates artifact and compiler witness, workspace, recorded source hashes, and Cargo manifests/configuration/toolchain and selected lock closure against the next source root. A missing, stale or unreadable result rebuilds; only the normal stage:complete result:fresh event establishes accepted reuse. Other changed inputs may still invalidate the emitter. No build or mutation was initiated.

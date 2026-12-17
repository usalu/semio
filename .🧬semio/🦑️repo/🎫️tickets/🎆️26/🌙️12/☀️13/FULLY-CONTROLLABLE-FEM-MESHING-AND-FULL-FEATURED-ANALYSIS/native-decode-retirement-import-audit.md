# Native Decode Retirement Trait Import Audit

`NativeDecodeWithRetirement` is the canonical extension trait on `NativeDecodeControl`. Production call sites audited below are either directly typed `NativeDecodeControl`, `Option<&mut NativeDecodeControl>`, or closures whose API passes `&mut NativeDecodeControl`. The imports add method resolution only; no grant, callback, Source or ownership behavior changes.

- Framework: SPR history, JSON receiving source, MCP workspace JSON bridge, Store operation and owned replay, derived operation/history/report replay, paged one-item owner and mutation apply, Store command receiving cursor, composition-open receiving, Store bundle, and window-config preview.
- Product code: puzzle candidate and inverse receiving, energy original snapshot bridge, XLSX diff and its candidate/post preflight modules, and drawing retained wire receiving.
- Test support: original snapshot owners and IO testing use actual native decode controls and now import the trait.

The native decoder itself and its continuation re-export/import the same trait. Default array/pair/native-owned refusal and IO control were owned separately; the job receiving state belongs to the coordinating agent. Receiver controls for encoded work and original retirement loans were not bulk-rewritten.

The duplicate `cancel_unstarted_recovery` frame method was reconciled into one definition. It preserves the pre-existing no-child/no-producer guard and refused-allocation receipt path while adding recovery of an interrupted original grant. Rustfmt parsed the direct-import source files. No Cargo compilation or execution was started in this audit, so downstream compiler verification remains pending.

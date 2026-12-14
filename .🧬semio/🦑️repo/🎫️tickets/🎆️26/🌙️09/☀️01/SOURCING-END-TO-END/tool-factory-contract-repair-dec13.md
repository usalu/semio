# Factory Contract Registration Repair — 2026-12-13

The ea5ad managed component build reported E0599 in the app declaration factory registry: `execution_contract_of` does not exist on the bounded `ToolJobFactory` interface. The live canonical trait supplies one `execution_contract()` for the complete factory. ActionBus validates that value once and stores it for each newly registered key. The registry now obtains that exact typed Copy value before moving the factory into `register_once`, and records it for each previously validated tool key. Existing key, schema, owner, classification and publication-lane checks remain unchanged.

Scoped repo limits passed. The ticket source/SQLite law passed 1 test and 7 assertions in run 20261212T235338843Z-77414-9wsd9z; an initial test incorrectly expected a borrowed key in ActionBus and was corrected to the actual owned key. Existing mounted Rust factory registration tests remain unrun; this is not a Rust compilation verdict. No second compiler or installer was started.

Separate observation: ActionBus register_once returns success for an existing key with the same type/name/schema without comparing the current contract to its previously stored contract. This behavior predates the fix and is not changed here. Whether a differing contract is possible for a repeated live factory needs a separate authority review.

## Repeated factory authority

`ActionBus::register_once` now requires the existing stored complete `ToolExecutionContract` to equal the incoming contract under the same registry lock as its existing type/name/schema comparison. A mismatch or missing stored contract returns the existing DuplicateKey before any new keys are registered. Identical retries remain idempotent; aliases and existing recovery paths are untouched. A mounted Rust regression exercises identical retry and a mixed new/existing retry with changed valid output bound, checking no partial insertion and unchanged original wire bounds. Rust compilation is pending.

The language-neutral cases in tool-factory-idempotence-dec13.json and independent SQLite/source law passed together with the registry parity law: 2 tests, 25 assertions, run 20261212T235501825Z-79021-k7yxmf. The SQLite model corroborates the intended atomic key set; it does not execute Rust. Scoped ActionBus limits passed (13 files, one compile unit).

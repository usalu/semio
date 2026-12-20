# Scoped Receiving Repair

The active native build reported that `OriginalReceivingOperation::ReceiveScoped` was missing. The owner now declares the callback and optional observation handler used by the current scoped state and context code. Its predicate marks the operation as typed and non-retirement, so the existing Source scope accounts for retained output. Three unused old receiving variants were removed because the current state match and callers use the scoped operation.

A Rust unit law reads a language-neutral typed/retirement fixture. AJV independently accepted the fixture and a source check matched both predicates. The Rust law and current build have not run yet.

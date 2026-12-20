# Retirement Decoder Compile

The Draw native check reported E0308 in `decode/♻️retirement/🦀️.rs`: recovery expected the original `NativeDecodeControl` but received its retirement wrapper. `finish_recovery` now forwards the wrapper's original decoder, matching the neighboring forwarding methods and the recovery loan's contract. The coordinator is running the native check; this change has not independently been compiled.

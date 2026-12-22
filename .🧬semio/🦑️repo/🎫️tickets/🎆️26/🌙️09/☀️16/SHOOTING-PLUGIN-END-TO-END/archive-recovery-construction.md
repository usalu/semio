# Archive recovery construction

The archive recovery constructor ran under an original construction API accepting `ValueError`, but its callback could return an `OriginalTurnFailure`; converting the latter into a borrowed JSON error would discard its typed causes and receipts. The only caller’s fallible step is a live instance registry lookup. It now borrows the exact cell and propagates the same `Fault` before original construction. The Arc clone and recovery allocation happen inside the admitted construction callback.

A born lease can exist while its original admission is still settling. Its subsequent turns now settle that original admission without reconsulting a possibly changed registry, and cannot advance until settlement returns ready.

The neutral `🔣️archive-birth.json` covers missing and present instances, denied and funded creation, a born unsettled owner, and an already settled owner after registry loss. SQLite independently validated all five laws. Rust regressions cover missing-instance refusal and constructor non-entry under a short grant, but have not yet been compiled. No duplicate Cargo build was launched.

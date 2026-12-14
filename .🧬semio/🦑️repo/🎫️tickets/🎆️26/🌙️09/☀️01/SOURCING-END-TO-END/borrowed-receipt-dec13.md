# Borrowed Capacity Receipt

The managed installer compiled 474 artifact messages and then failed because the borrowed receipt’s `Checked` and `Pulse` initializers omitted the newer `released` field. A borrowed receipt checks its ancestor’s grant without releasing it; both initializers now set `released:false`. If the real owner removes the row later, the existing missing-grant check reports lost custody. The owned receipt still records actual release observations.

A ticket source-wiring test and independent SQLite truth table passed one test / five assertions. Scoped limits passed with the ledger host-test unit near its line limit. This does not execute the Rust receipt; the next managed installer is the compilation check.

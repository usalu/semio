# Native factory route vectors

`native-factory-routes.json` specifies snapshot, bounded-native, zero, one, and two factory route selection, including unknown tools. `native-factory-routes-oracle.py` independently computes the selected owner using SQLite ordering. The fixture is a contract for the selector; it is not itself a test of the Rust macro. Connect these cases to the macro's native probe and verify the actual returned route and construction call.

Attempted `repo tools exec python -- <ticket>/native-factory-routes-oracle.py`; it remained queued behind machine capacity and was cancelled. Neither the SQLite oracle nor Rust macro has been executed in this audit.

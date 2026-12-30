# Cancel during library export

When a library file export was preparing its bytes, Cancel aborted the operation signal, but the save handler ignored it and subsequently opened the file picker or download. The mounted regression reproduced one unwanted save call.

The handler now passes the abort signal into library file preparation and checks it again immediately before opening the save operation. The latter also protects against a slow non-cooperative preparation. A neutral cancellation fixture drives the expected outcome and SQLite independently validates that outcome.

Validation: the full mounted DocumentLibrary Vitest suite passed 32/32 after the pre-picker check; after threading the signal, the targeted mounted regression passed 1/1 and verifies the signal has actually been aborted. This does not claim a native picker already shown can be dismissed programmatically.

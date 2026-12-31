# Window utility retirement

The ordinary single-window close dispatches WINDOWS_RETIRED, which clears the shell reducer utility state but previously left the separate versioned utility cell unchanged. Mode-window gesture readers consume that cell, so reopening the same ID could restore an armed utility.

The shell retirement dispatcher now invalidates matching cells and immediately refreshes the utility ref from the retired store. Retiring a cell advances its generation even when its value is already null, so a control observed before close cannot write into the reopened window. Unrelated window cells are untouched. Program-instance replacement uses the same ownership predicate.

Validation: the input-ledger suite passed 22 tests; a mounted React pair using the real gesture readers passed (1 test, 4 assertions); and the JSON sequence matched an independent SQLite implementation (included in the suite). A focused TypeScript check of the three changed production sources passed with zero errors. The mounted test exercises the actual reader and retirement primitive, not a fully booted OS shell.

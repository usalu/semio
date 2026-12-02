# WFC 2D Editing and Persistence

On 2026-12-02, the WFC 2D SQLite snapshot suite and two-room-corridor example suite ran through `repo tools exec bun -- test` with their explicit paths: 11 tests, 196 assertions, 0 failures.

The corridor example is instantiated, checked for valid references and canonical ordering, pinned, and restored with the inverse mutation. The persistence suite drags its corridor slot, checks the resulting coordinate, applies its inverse, changes a seed, and serializes and reconstructs all four authored examples. It independently opens SQLite output with Bun SQLite, checks integrity, foreign keys, schema and rows, modifies a stored stroke and reads it back through the implementation; it also exercises invalid input, cancellation, per-pixel edits and PNG encoding/decoding via pngjs.

This proves the covered model operations and persistence adapters. The test does not run the WFC solver, mount the editor, or perform a user interaction in the OS host. No product defect was reproduced.

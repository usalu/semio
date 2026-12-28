# Window utility restoration

Restored the shared viewport utility used by World3d, Canvas2d, InkCanvas and Board2d. It resolves live per-surface window registers, explicit clears and app tools, subscribes to register changes, and holds a pane’s pending pointer gesture through the existing input barrier while siblings remain responsive. No genuine copy was found in the current tree or local git history; this implementation follows the existing context and interaction contracts.

The shared neutral precedence cases agree with SQLite (1 test, 8 assertions). The mounted Ink interaction suite passed 24/24 against snapshot sha256:259d005d32f3, including pending, refused and cancelled gestures; an unrelated NodeGraph overlay changed during the run. The focused strict TypeScript command found no diagnostics in the restored module, but exited 2 on nine existing UI module diagnostics. Other host tests reference missing window-utility fixtures and were not run.

# Document library rename composition

The library rename input treated every Escape as cancellation. When an input method reports Escape as part of an active composition, it removed the editor and discarded the rename draft. The mounted regression failed in that case before the change; ordinary Escape already cancelled as intended.

Escape now cancels the rename only when the native keyboard event is not composing. A language-neutral fixture covers both cases; SQLite supplies an independent expected-state calculation. The test mounts the real component with an explicit in-memory library lifecycle double; it does not exercise browser persistence or a physical keyboard.

Validation: the focused mounted suite passed 2/2. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-rename-composition-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.

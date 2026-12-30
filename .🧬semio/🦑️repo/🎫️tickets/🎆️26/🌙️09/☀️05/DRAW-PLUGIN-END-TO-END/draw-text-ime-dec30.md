# Draw text IME lifecycle

The text overlay relied only on each event’s isComposing flag. During an active composition, an Escape or Ctrl+Enter key event without that flag closed and committed the field; similarly an over-limit provisional input without the flag was reset before composition ended. Mounted regressions reproduced both behaviors.

The overlay now tracks composition start and end for the current text session, using it alongside the event flag. Escape and Ctrl+Enter stay with the active input method; over-limit provisional text is left intact until composition ends, then the existing limit refusal applies. The state resets when the edited overlay changes.

Validation: full mounted text-overlay suite passed 15/15. Neutral fixtures cover both keys and provisional text; SQLite independently specifies the final action. These are simulated DOM composition events, not a live IME/device test.

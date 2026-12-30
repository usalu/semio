# Takeover control single-flight

The tab handover layer coalesces concurrent takeover requests, but each activation of the save-state control independently awaited that same promise and called the shell reopen path. Rapid activations could therefore reopen the editor more than once. Both English and German mounted cases reproduced two callback invocations before the fix.

The save-state control now admits one request while pending, disables the action and announces localized progress. The shell's callback stays pending through the editor reopen, rather than only until lock acquisition. A rejected request re-enables retry. The neutral fixture checks both languages, with i18next independently rendering the progress text; the shell completion boundary is source-checked.

Validation: the full mounted save-state suite passed 16/16. One earlier attempt was stopped before collection by the host memory warden; the focused red and final green runs both completed. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-takeover-busy-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket. This is mounted jsdom and source evidence, not a live multi-tab test.

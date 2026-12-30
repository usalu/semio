# Close guard modal isolation

The shared guard now uses the shell-scoped Dialog, portal, overlay and content primitives. The shell portal and isolation root preserve isolation within the owning shell; standalone use remains page-scoped. The existing controls and focus on Stay/Cancel remain, Escape calls the existing keep handler, and outside pointer interaction does not dismiss the guard.

The mounted shell regression failed before the change because the guard was outside the shell portal (run `20261229T202118539Z-55872-menk22`). The focused DOM suite passed all seven cases after the change (run `20261229T202331354Z-65883-agidxs`): shell portal placement, inert/aria-hidden background, redirecting outside focus, Tab and Shift+Tab wrap, Escape and focus restoration, direct close actions and backup gating, and existing localized retry/progress coverage. The DOM fixture tests the existing dialog behavior in jsdom; it is not a real-browser visual test.

The older direct close test is outside the DOM suite include pattern (run `20261229T202220770Z-60690-vhihoz`), so the owned mounted suite includes a direct-close regression. Targeted typecheck was cancelled while waiting for machine capacity (run `20261229T202220771Z-60689-s4j84h`); no typecheck result is claimed.

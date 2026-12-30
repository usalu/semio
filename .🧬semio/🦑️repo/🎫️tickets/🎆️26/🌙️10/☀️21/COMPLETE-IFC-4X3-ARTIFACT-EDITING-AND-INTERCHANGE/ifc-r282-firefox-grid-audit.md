# R282 stock Firefox last-body grid verification

The isolated Firefox BiDi driver authenticated the eight-file package `🗑️generated/r282-auth` against manifest `ed924a335ada0e7bccc31998021a89f1b987cf1df7da246732d7f4a7a80eeaa0` before and after the run. Stock Firefox 162.0.1 passed `20261230T001238105Z-84411-5d82p3`.

The ticket-only helper `ifc-firefox-grid-last-body-run.ts` loads a source-derived official grid-placement file retaining the original #293 body while unsetting the other 34 body representation links. It paints all ten grid axes, hides #293 and confirms the axes, Measure and PNG stay available. Disabling the reference layer removes the axes and disables Measure and PNG while keeping the toggle available; reenabling restores all ten. Grid #283 can be focused and hidden, and Show Hidden restores both body and grid. The native IFC download matches the exact input bytes, SHA-256 `3ea63828de98935ffc81173da647bc239bbe4764e8f37f66f161dd4bec1a2bc4`. Controls are activated by scripted DOM clicks; this is a second-engine functional check, not a physical keyboard claim.

The run also completed the existing actual opening-edit smoke. Ordinary and registered test sources were not changed. No additional structural preview defect was established in this verification.

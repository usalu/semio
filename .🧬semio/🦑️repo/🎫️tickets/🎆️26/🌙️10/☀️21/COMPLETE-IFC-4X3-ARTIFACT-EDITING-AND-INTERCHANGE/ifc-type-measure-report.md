# Type preview distance measurement candidate

The ticket-only `ifc-type-measure-overlay.ts` exports `typeMeasureSource` and `register`; `ifc-type-measure-plan.json` pins the exact R175 app preimage and transformed postimage. No ordinary source was changed.

The existing perspective-aware face picking and frame freshness checks now accept the active IFC4.3 type view for measurement, and the marker renderer uses the same visible view. Type preview geometry remains ineligible for ordinary entity selection. Type exit clears and closes measurement; existing section-change and model-replacement paths clear points and invalidate pending picks. IFC4.3 preview coordinates are already in metres; the existing verified scale requirement for earlier editions remains unchanged.

The independent extracted-source suite passes 7 tests / 23 assertions (20261229T125435769Z-23799-s7ycjj), with a Three.js 2 m distance oracle, type selection refusal, stale-frame checks, marker rendering predicate, verified and unknown earlier-edition units, and a delayed pick invalidated by a section change. It uses a simulated painted triangle and frame, not a browser. Baseline type measurement was unavailable (20261229T125252940Z-19653-bn4u3r). Strict TypeScript passed (20261229T125242157Z-19038-qmnco4). No browser or managed build ran in this lane.

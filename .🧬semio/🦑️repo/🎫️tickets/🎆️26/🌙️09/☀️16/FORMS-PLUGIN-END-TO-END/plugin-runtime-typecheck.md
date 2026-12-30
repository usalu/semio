# PluginRuntime strict typecheck

The working-plane strict source graph reproduced six PluginRuntime diagnostics (20261226T222339351Z-38206-42ylkm). The kernel `PluginDispatchHintV1` now carries only dispatch ordering; the started-operation observer is an internal callback and now declares its own precise operation ID/generation callback type. This also supplies contextual typing to the turn driver without changing dispatch hints or behavior.

The linked-read host produces the native diagnostic `Fault` shape. Its local fault literal is checked against that canonical type, and `encodeFaultPack` continues to supply the required zero `retainedProgress` counters; the test asserts the complete decoded shape. The retained UI refresh accepts a missing locale and passes an empty locale to the established no-default localization helper, showing both languages rather than throwing during fault rendering. Both render-fault and intake-refusal paths have coverage.

The missing-locale regression failed before the change (20261226T222542603Z-94539-vuq12v). Final linked-read and render-fault tests passed 19 cases (20261226T222908951Z-89556-hx8qns); intake-refusal locale test passed (20261226T222701728Z-30173-ns2gh9); operation observation Vitest passed 12 tests in four files (20261226T222617529Z-11391-xh6v4s). Final strict working-plane graph typecheck passed (20261226T222908952Z-89555-egyu04). No full production build or browser run was performed.

A separate store-side linked-read host currently encodes a fault without `retainedProgress`; whether that path reaches native Fault decoding is a separate investigation.

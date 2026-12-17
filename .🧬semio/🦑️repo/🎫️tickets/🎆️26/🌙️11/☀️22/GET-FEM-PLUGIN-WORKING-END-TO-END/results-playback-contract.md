# Results Playback Contract

The 2D and 3D results config initializes and exchanges durable playback and contour settings and composes the drawn animation from the transient clock. The shared clock implements resting state, conversion, advancement, and per-window remembered state for panel projection. The clock laws exercise loop, once, ping-pong and settings/clock composition.

Removed duplicate remembered-clock lookups from each editor's Results panel. The subsequent native production bridge build succeeded, and its Results transient inventory matched the `set-playback-clock` schema. The same check matched all 39 document mutations for each dimension. Ajv validated the four per-window partition updates and all three codec fixtures against JSON Schema and rejected an out-of-range phase and omitted playback state.

The focused native Results-state suite passed all 11 tests. It checks per-window separation, loop and ping-pong advancement, the stopped final frame of a one-shot run, config and transient codecs, mutation inverses, and publication and retirement under tiny grants.

The WebAssembly editor build found the missing `addressed_playback` publisher used by both command modules. Each editor now emits a sparse config patch with just the playback settings and addresses it to the requested Results window. The neutral config fixtures now compare the published mutation with the complete expected config, including preservation of the camera and selected analysis. The 2D fixture passed after this change.

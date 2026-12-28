# Utility and window projection

`UtilityDefinition.groupLabel` exists in the neutral manifest schema, Rust struct, and Rust TypeScript metadata row in `🧬️schema/📽️projection/📖️rows-t-z/🦀️.rs`, but is absent from the current generated TypeScript. The same row defines the `catalogueState` WindowEngagementControl variant missing from the generated projection. Both require the canonical exporter, not renderer casts or hand edits.

A field-name comparison of the Rust and generated records found no other differences among WindowKindDefinition, WindowOptions, WindowEngagement and its eight associated record types (run `20261227T001349399Z-69328-c8tki2`); WindowEngagementSlot variants also matched. Focused renderer tests use the shared language-neutral fixture to verify English and German group names and the overlay's priority; light Vitest run `20261227T001441370Z-73910-bcjs2p` passed both tests. The exporter is owned by the coordinator and remains pending.

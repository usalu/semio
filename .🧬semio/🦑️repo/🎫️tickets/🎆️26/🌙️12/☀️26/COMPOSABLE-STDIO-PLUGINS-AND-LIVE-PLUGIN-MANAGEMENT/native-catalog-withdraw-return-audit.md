# Native catalogue withdrawal and return

Correction to the initial analysis: although `plan_native_roster` selects insertions only when neither resident, known nor suppressed, successful non-unload publication in `Shell/.../🧩️plugins-chat/🦀️.rs:1857–1861` removes IDs absent from the fresh `known_groups` set. A normally settled source withdrawal therefore clears the known marker; a later return is eligible for insertion unless explicitly suppressed. The earlier claimed unconditional return bug was incorrect.

The `Ok(recorded)` outer branch performs that known-set cleanup even when the inner delayed settings receipt reports an error (1863–1865), so a settings-recording failure alone does not leave the old marker. A publication failure retains the old resident and does not establish a successful withdrawal. No concrete unresolved return bug is established by this inspection. The closest portable fixture is `🧪️native-roster.json` adjacent to plugins-chat, consumed by its `plan_native_roster` tests; an end-to-end withdrawal/settlement/return law would also cover the cleanup boundary.

Read-only inspection; no builds or product edits.

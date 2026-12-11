# DIN V 18599 transparent-area ratio UI

The shared zone-tree window lists each zone's envelope elements and the optional transparent-area ratio in English and German. The viewer reads the same state. The editor displays an explicit unset state, offers an action to set zero, then a numeric input and an explicit clear action that sends null to `elements[id=...].transparentAreaRatio`. This distinguishes a deliberate zero from an unset ratio. The model's typed event validation owns the 0–1 boundary.

The language-neutral handcrafted fixture includes the expected labels and actions. Its editor UI test dispatches null, zero, 0.4 and null through the typed path and checks the authored state, visible action and both locales. `repo test` dry run routed the file to the DIN 18599 editor handcrafted integration test; no integrated test or browser run was made to avoid concurrent heavy builds. The viewer shares the same render path but its new ratio display has not been separately exercised.

# Consent Stall Registration

The door already registers the repository consent check, and the consent-stall module implements registration and lookup. The owned-execution entry had lost its registration export and its lookup for native commands. Both were restored, with explicit per-command checks retaining precedence. The default type again includes the existing optional sampling and cooldown fields. No consent verdict is bypassed.

The already-authored default-watch fixture also lacked its JSON schema definition; the closed case definition was restored. The focused real-child integration test passed all 11 assertions for registered waiting, explicit denied override, and outside scope.

# Browser command form reveal

A command opened from search now waits for its own Execute button inside the initiating shell root. The command registry and the reveal effect use the same address-to-element mapping. The effect scrolls once and moves focus to the first enabled argument only when the document has no active control.

The mounted regression reproduced a stale command form being scrolled while the requested form was still mounting. Its neutral fixture includes an outer shell and its embedded shell showing the same command address and a prefixed stale command in the initiating shell. All three canonical React reveal tests passed and the five selected TypeScript sources reported zero diagnostics. The independent browser AgentBridge suite passed all 26 tests, including the mounted hooks.

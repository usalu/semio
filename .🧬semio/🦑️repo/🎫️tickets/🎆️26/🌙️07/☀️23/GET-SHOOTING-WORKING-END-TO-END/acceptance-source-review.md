# Acceptance source review

Three source-proven harness assumptions would have produced false negatives on the current React composition:

- Shooting declares Move, Rotate and Scale in one `transform` utility collection. The utility ribbon starts with collections folded unless a leaf is already active. The geometry smoke now opens the real `group:transform` picker before locating a hidden tool. A focused check exercises the actual action-bus derivation and ribbon planner.
- The shared Select focuses its listbox and indicates the current option with `aria-activedescendant`; its focused element's text includes every option. The keyboard smoke now reads the active descendant instead of requiring the focused listbox's full text to equal one option. A jsdom check demonstrates the original mismatch and checks both active options.
- Mobile flattens Model and Icon into one active window stack. The mobile smoke now taps the declared Model and Icon tabs as it moves between orbit/import and preview instead of waiting for both bodies simultaneously. The test checks the source-declared names, mobile stack and tab role.

The focused contract run passed three tests and 16 assertions (`20261227T013058279Z-22457-zwrwlm`); all three browser scripts passed a standalone TypeScript check (`20261227T013125059Z-23177-ipvm5p`). The source also confirms the compact Menu → File submenu roles and English/German import/export labels, the two measure IDs and value stamps, the 3D focus target, and the mounted gumball hit stamps. The bounded pointer grid, actual touch layout, archive restoration, localized runtime and other browser-dependent behavior remain unverified. No Chrome session, release build or production edit was started.

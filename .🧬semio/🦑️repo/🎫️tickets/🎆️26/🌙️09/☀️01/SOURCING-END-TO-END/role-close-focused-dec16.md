# Focused Role-Close Retest — 16 December

`role-close-focused.ts` is prepared for the next native candidate; it has not been run. In each locale it waits for the four Editor panels, performs four Viewer → Editor round trips, verifies the Viewer Table and all four Editor panels and pressed role state on each transition, then explicitly fails if the captured console includes `original-turn.semantic … UnsupportedOwner`, `plugin close retains an original frontier`, or `original lifecycle receipt differs`. It writes the actual verdict and full captured fault lines under the selected generated directory.

The TypeScript entry parsed and bundled with Bun (`20261216T014435007Z-61748-n8x9yh`); this is syntax validation, not browser proof. Run only after the next candidate is ready, substituting its origin if it differs:

```sh
SOURCING_URL=http://127.0.0.1:6082/ JOURNEY_ARTIFACTS=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/role-close-native-dec16" repo capacity run --memory=768 --cpu=1 -- repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/role-close-focused.ts
```

Inspect `role-close-focused.json` and both `role-close-console-*.txt` files; the generic journey roster does not define this focused case. No browser or native candidate was started by preparation.

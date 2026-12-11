# Clipboard Shortcut Ingress

The identity driver presses Paste once after Undo; its row wait only observes. The input ledger records two separately admitted Paste operations. The React app keybinding and command palette both register document keydown listeners; the app deliberately leaves Paste uncancelled to receive native clipboard data, while the palette also matches the app-owned Paste command's `mod+v` binding. Effect re-registration can reverse their order.

The app route now claims the keydown without cancelling its default, and the command route yields to a matching app-owned Paste binding even when it runs first. The claim also prevents another app listener handling the same event. The focused regression exercises both listener orders and checks that one nonempty native paste reaches the app route. The mounted journey's opt-in telemetry additionally records keydown and paste events for correlation with ledger admissions.

`repo test-file` was blocked before executing tests by an uncaptured `@tailwindcss/vite` import in an unrelated CAD Vitest configuration. Its source snapshot predates the final changes. A mounted-browser rerun remains necessary to confirm the observed duplicate's route and the final behavior.

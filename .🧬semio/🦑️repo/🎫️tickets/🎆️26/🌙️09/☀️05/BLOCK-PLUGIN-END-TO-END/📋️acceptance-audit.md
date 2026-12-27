# Block acceptance audit

## Browser and release

The release checkout at `/Users/ueli/Documents/blocks.semio-tech.com` was reported by the coordinator to contain only a tracked README. A deployable browser entrypoint and production build are therefore not established by that checkout. Verify a real built and served release, including deep-link reload and asset resolution, before claiming the Pages path works.

The checked-in Storybook stories are useful visual harnesses, but do not establish end-to-end plugin behavior. `✏️s/🧑‍💻dev/🧱️block/📖️stories/🎭️2d-board/🧪️.story.tsx` documents that the board canvas is blank without the board-2d WASM session factory and that commands use a story-local reducer. The 5D world story also uses a local reducer. Both should be checked against the live working tree before relying on this historical tracked snapshot.

## Prioritized acceptance

1. Boot the actual release browser app and load a real example in 2D, 3D and 5D; verify canvas pixels and 3D mesh fetches, not only textual overlays.
2. Exercise add/edit/remove, selection and undo/redo through the real plugin session; save, reload, and confirm persisted state and linked 2D/3D views. Verify export/import round trips and failure messages.
3. Exercise keyboard focus, accessible names, and narrow mobile viewport with touch interaction; verify controls remain reachable and canvas interaction does not block scrolling or navigation.
4. Serve the production build at the intended Pages base path and verify direct navigation, reload, WASM and mesh asset URLs, and error handling when assets fail.

## Available harnesses and limits

Story entrypoints are `✏️s/🧑‍💻dev/🧱️block/📖️stories/🎭️2d-board/🧪️.story.tsx`, `🎭️3d-world/🧪️.story.tsx`, `🎭️5d-board/🧪️.story.tsx`, and `🎭️5d-world/🧪️.story.tsx`. Their coordination module lives at `✏️s/🧑‍💻dev/🧱️block/📖️stories/🧭️coordination/🟦️.ts`. These use real example documents, and the 5D world story resolves meshes from the framework catalog; they are not a substitute for an integrated browser acceptance test. The block package includes Rust and TypeScript owned tests under `✏️s/🔌️plugins/🧱️block/🧪️tests` and the respective artifact test directories.

Repo project discovery via `repo show projects` failed because the sealed Rust partition is missing; the correct integrated build/test target could not be established in this audit. No browser acceptance test was run.

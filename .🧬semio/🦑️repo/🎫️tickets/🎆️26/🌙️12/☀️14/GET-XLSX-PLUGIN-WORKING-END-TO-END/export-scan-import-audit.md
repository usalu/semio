# Renderer export scan import audit

The current canvas footer imports missing `🏛️ShellHost/🔀️document-switch/🪟️cover/🟦️.tsx`. The live `📚️DocumentLibrary/🪝️shell/🟦️.tsx` exports `ShellDocumentSwitchCoverV1({ locale: string })`, with busy, handover and stalled-document behavior. Preserve that implementation and its ownership; a static cover would lose behavior. The adjacent cover directory currently contains only its JSON.

The shell locale picker imports missing `🌐️LanguageSwitch/🔣️.json`; it requires a `prompt` and `name` for every framework `SHELL_LOCALES` member and shows each language in its own language without a preselection. No live indexed copy was found.

MediaTransportHost and IconRenderHost import missing `⏳️HostActivity/🟦️.tsx`. Their call sites require `message`, optional `error`, `detail`, `progress` (`label`, optional `value` and `max`) and `action` (`label`, `run`). Progress, cancellation, retry and error affordances are active contracts. An older shared-border ticket records the same owner path, but no current local implementation was found. This audit did not establish an intentional removal or a matching peer copy.

The scan source `site-publisher-1224/exports.ts` passes the actual importer and resolve directory to esbuild for ordinary imports; its on-load TypeScript transform supplies the loaded file's directory. It skips plugin handling for entry points and queues existing `new URL(...)` targets as independent entries. Without the exact ambiguous root diagnostic, a transform-relative false positive cannot be established. No build was run.

## Repair and focused validation

The locale picker now owns its neutral English/German choices alongside the component, using the existing site wording and framework language names. The canvas footer imports `ShellDocumentSwitchCoverV1` directly from its existing DocumentLibrary owner. A React Testing Library interaction test verifies all framework locales have prompts and buttons, no choice occurs before interaction, and each button emits its own locale. `repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config <ticket>/locale-picker.vitest.mjs` passed: one test, one file. The broader export scan and mounted document-switch integration remain separate checks.

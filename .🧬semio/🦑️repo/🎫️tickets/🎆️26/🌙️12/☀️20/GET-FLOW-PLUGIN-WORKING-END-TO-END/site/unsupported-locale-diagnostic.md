# Unsupported first-launch locale diagnostic

`unsupported-locale-diagnostic.ts` is an opt-in, receipt-bound diagnostic; it does not change the main Chrome gate or write promotion authority. It reuses the candidate receipt, pinned loopback server, real component admission, Flow graph helper, Playwright and existing page/request watchers. Each of the two cases opens a fresh browser context with `fr-FR` and forces both navigator language properties to that sole unsupported locale. It requires the real shell picker with both English and Deutsch options, no selected/focused option, no stored locale event and no mounted graph; it explicitly chooses English in one fresh context and German in another. It then requires the actual Flow graph, HTML language and the selected shell preference event, reloads the same page in the same context and requires those facts again without a picker. The manifest receipt must remain unchanged, and page/request errors fail the case. Reports go to the ticket generated acceptance directory.

The observed shell picker is `main[role=group][data-slot=shell-locale-picker]`, with `button[data-locale=en|de]`; the names are sourced by the shell from `🌐️LanguageSwitch/🔣️.json`. `ShellHost/🟦️.tsx:189-198` commits the choice before mounting. The preference event is read from `localStorage["semio.os.config"].preferences["os.config.ui-preferences"]`; this is an observation of the existing persisted event log, not a synthetic preference injected by the test. The browser locale override occurs before navigation on a new context. Source provenance does not prove the candidate contains these paths or that they work.

The neutral `unsupported-locale.schema.json` and `unsupported-locale.cases.json` were written before the diagnostic; `unsupported-locale-check.ts` checks twelve pass/refusal examples through the isolated verdict and independently validates their schema with Ajv. It passed `20261229T204557164Z-49714-j83tne`. Bun parsed the diagnostic (`20261229T204508807Z-46655-ajddod`); the no-argument invocation correctly refused before launching a browser (`20261229T204536297Z-48550-mi4lo2`). Neither is a real candidate result.

When the authenticated release candidate is available, run from the workspace root with the installed repo binary:

```text
repo tools exec --light bun -- <ticket>/unsupported-locale-diagnostic.ts <published-candidate-folder> chrome
```

The command checks a reload in the same fresh context. It does not prove browser-process restart, profile reuse across runs, other languages, mobile, cross-device synchronization, screen-reader use or full application acceptance. No candidate browser has been started for this diagnostic.

SHA-256 at preparation:

- `unsupported-locale-diagnostic.ts`: `257c7d09f515bf889040b325b93d840137a54f3f4b84823f7894a4a8a358eb96`
- `site/unsupported-locale-verdict.ts`: `89f6c37400e810a516d96fc9a1ae50005905b2e3dfd1c40c568b8e868c6edc20`
- `site/unsupported-locale-check.ts`: `d438ddc0da3f587a22d523e0c93847f741177a3be4b681f6285171d28ce77a91`
- `site/unsupported-locale.schema.json`: `151d5801691bd55908b5324a0d1c5b2f4a9d16984feaaaaf6cf2de480968888e`
- `site/unsupported-locale.cases.json`: `ea6fcad0e44ab8f5fc59a2d2a03f347fe52446c803f531a58574d572e9266fc7`

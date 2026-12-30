# Default submission confirmation

The four-case Chromium baseline `20261229T142120573Z-87291-uqq111`, using staged build `80f921de1f7e`, ended with four failures. Each first failure was a 15-second wait for the missing optional `forms-try.thanks.title`:

- English ranking: keyboard reorder assertions passed; the submit confirmation snapshot showed “Your response was saved.”
- German ranking: keyboard reorder assertions passed; the submit confirmation snapshot showed “Ihre Antwort wurde gespeichert.”
- English date/time: review assertions passed; the submit confirmation snapshot showed “Your response was saved.”
- German date/time: review assertions passed; the submit confirmation snapshot showed “Ihre Antwort wurde gespeichert.”

The first failed assertion prevented the later ranking results and date/time persistence/reload assertions from running, so the baseline does not establish those outcomes. The current renderer emits `forms-try.thanks.title` only when a custom title exists; its default submitted paragraph is `forms-try.submitted.0`. Ranking, date/time and decimal journeys now assert the exact localized default message using that key. Their downstream response, reload and export checks remain intact. Existing main journeys assert custom titles from `journeyForm` or explicitly configured `thanks.title`, so they retain their title assertions.

Playwright discovery `20261229T150122342Z-12198-rdxnko` found six cases across all three journeys and both locales. Ajv validation `20261229T150129891Z-12667-buemhk` accepted the changed date/time and decimal fixture schemas. No new browser execution is claimed.

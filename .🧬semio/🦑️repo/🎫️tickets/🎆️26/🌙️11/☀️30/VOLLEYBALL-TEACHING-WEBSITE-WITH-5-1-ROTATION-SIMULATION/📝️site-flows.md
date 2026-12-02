# Site Flow Audit

- The first-visit language gate retained the address, but removing the focused language button left focus on the document body. Focus now moves to the destination main landmark after selection; stored-language visits retain normal initial focus.
- Landscape phone simulator mode hid both the main navigation and phone tabs. A compact, touch-sized home link now remains available in a labelled navigation landmark.
- Malformed percent escapes in hash path segments caused `decodeURIComponent` to throw during rendering. Invalid segments now remain undecoded, allowing unknown routes and content identifiers to resolve safely.
- Added language-agnostic scenarios and executable route and accessibility regressions. The platform `URL` independently verifies that malformed hash strings survive browser address parsing.

## Verification

- Initial focused test run: three new regressions failed before changes.
- Focused Vitest routes and accessibility run: 43 passed, 4 long-level tests skipped.
- Long-level accessibility run: 22 passed, including simulator keyboard cases. `axe-core` is absent, so its optional check did not run an axe audit.
- `repo test @teaching/volleyball-site` returned without a test report; direct Vitest was used as the available fallback.

## Production Artifact Axe Audit

Chrome and axe-core 4.10.3 scanned the prior `release-check` production artifact at 1440 × 900, 390 × 844 and 844 × 390, including contrast rules. English home, simulator setup, systems, techniques, rules, lessons, glossary and settings had no axe violations. A separately started indoor simulator session also had no axe violations at all three sizes. The audit used Playwright with `bypassCSP` only to inject the local scanner; the artifact itself was unchanged. This baseline predates the latest source changes and is not a substitute for rechecking the final build.

The bilingual first-visit gate reports `html-has-lang`: the document intentionally has no default language, while each English and German section is individually tagged. An experiment setting `lang="mul"` suppresses the warning. [RFC 5646 §4.1](https://datatracker.ietf.org/doc/rfc5646/) discourages `mul` when individual elements can be tagged; [W3C internationalization guidance](https://www.w3.org/International/techniques/authoring-html/html-script) permits leaving the root language undefined for content aimed at speakers of multiple languages. No markup change was made solely to suppress this automated finding. Automated results do not replace manual assistive technology or keyboard testing.

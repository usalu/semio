# BIM Pages installer gate audit

## Finding

`pages-install.ts:219–220` combines the current and committed tree lists and rejects every duplicate. `site/upgrade-custody.mjs:59–60` requires each list to contain the complete corresponding release tree set. Consequently any immutable tree shared by the two releases, including every tree when the checkout has the committed release, rejects a valid baseline before acceptance. Validate each cohort independently and form a deduplicated retained union, retaining alias checks.

## Interoperability and custody

- The installer calls the browser verifier with bytes, digest, and candidate/component/release pins, and passes its returned identity to the speed verifier. Browser and speed proof canonical encodings match their constructors.
- The bundle reader requires exactly four pinned JSON records in physical relative directories. The browser proof directory must also contain the pinned visual-review.json and original absolute screenshot paths; the speed proof directory must contain house.json, office.json and empty.json. This ordering and colocation is required when assembling a fixture.
- Upgrade verification receives the baseline pin and independently derives committed/current release and asset pins. The apply path rechecks checkout and all acceptance evidence under the publication lock after staging and before installation; transactional verification checks the final inventory and publication receipt.
- The actual candidate and full acceptance run remain unavailable in this audit, so end-to-end acceptance was not demonstrated. Nested repo-managed Git stdout was verified clean.

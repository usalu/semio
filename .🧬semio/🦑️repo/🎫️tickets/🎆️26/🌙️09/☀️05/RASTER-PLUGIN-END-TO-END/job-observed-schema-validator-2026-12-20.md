# Job Observed Schema Validator

The observed refusal test validates two language-neutral fixture schemas: one declares JSON Schema draft-07, and the child refusal schema declares draft 2020-12. The live test used one default AJV instance, which only registers draft-07, so it threw before the independent SQLite decision checks. Updated `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️observed/🧪️tests/fixtures.test.ts` to use the existing AJV 2020 entry point for the 2020-12 schema and retain default AJV for draft-07.

Focused repo Bun run `20261220T204000885Z-53835-4ln2by` passed one test and 12 assertions. The earlier `20261220T065449219Z-36180-xjdbuk` suite passed, but that receipt alone does not establish its exact schema bytes, so the timing of the mismatch is unproven. An initial unprefixed Bun path was correctly refused by the repo tool before execution; the passing run used the explicit `./` path. No product runtime changed.

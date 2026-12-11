# Fleet Load Physical Memory Projection

The scheduler now projects `report.need.availableMegabytes` onto the fleet load machine row only when `need` is present. The closed `LoadRow` schema admits this optional nonnegative safe integer; `freeMegabytes` remains the distinct admission-adjusted value. The schema is loaded directly by both the server and reader, and no separate execution-schema runtime mirror was found.

The existing focused cooldown test first failed with expected `0`, received `null`. After the changes it passed: one test, 22 assertions, including the repository schema validator and independent Ajv validation for present, absent and invalid values. The test ran through managed lightweight Bun. No build, deployment, or live fleet operation was performed.

Changed files:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🧬️schema/🌐️remote-execution.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/🟦️.ts`

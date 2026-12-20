# Completion Group Contract Recheck

The current completion schema accepts prototype and release records, while the prepared completion reader requires a prototype roster. The current fixture tests rejection of release and mixed profiles, mixed cuts, missing completions, altered browser bytes and changed completion bytes. The reader retains model, browser, receipt and completion artifacts with their owners, verifies the receipt identity and bytes, and rechecks the group. No production or fixture edit was needed for the previously recorded schema mismatch.

Using the selected installed repo executable with the light Bun runner against live files, `completion-group.test.ts` passed one test with 38 assertions and `group-routing.test.ts` passed three tests with 38 assertions. These are isolated contract tests, not evidence of a complete Sourcing browser journey. The artifact-group fixture mocks the group storage port; it does not independently prove storage ownership enforcement.

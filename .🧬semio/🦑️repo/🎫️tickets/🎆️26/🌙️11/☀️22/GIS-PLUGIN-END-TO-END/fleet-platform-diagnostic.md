# Fleet Platform Diagnostic

Invalid explicit fleet platforms previously returned generic usage. The command now emits English and German platform-specific messages listing canonical IDs directly from the checkout execution schema. No aliases or routing changes were added.

A neutral JSON fixture covers invalid linux-amd64 and windows-amd64 and valid canonical IDs. Ajv independently validates the fixture against the platform schema. The focused command suite passed 3 tests and 81 assertions after the new regression first reproduced the generic usage. No native build was run.

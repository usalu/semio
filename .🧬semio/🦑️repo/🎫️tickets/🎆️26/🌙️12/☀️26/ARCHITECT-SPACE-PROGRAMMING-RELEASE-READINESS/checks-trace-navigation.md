# Checks trace finding navigation

Checks identifies the existing trace-link entry through register_row_at, but entry_group previously made its Show register action conditional on RegisterKey. Traces is a selectable Architect register without a RegisterKey, so its finding appeared with no navigation action. The existing entity group now uses the resolved register ID for its standard tree-row action; missing entities remain readable and non-actionable. English and German descriptions and action labels are unchanged.

The shared neutral vectors cover an existing trace in both locales and a missing trace. The independent SQLite and AJV oracle passed 1 test / 7 assertions. The native UI projection test checks the actual action, register argument, localized description and missing-entry refusal but was not run. A scoped source-limits request was cancelled while waiting for 2,048 MB of capacity, to avoid delaying active jobs.

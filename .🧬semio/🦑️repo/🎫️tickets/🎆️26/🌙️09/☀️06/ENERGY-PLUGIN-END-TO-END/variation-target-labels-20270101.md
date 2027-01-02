# Variation plan target lookup

The mounted variation preview now checks target presence and resolves individual labels from borrowed model rows. Building each label no longer allocates the full target chooser or copies unrelated names. The chooser still lists targets in authored model order. The shared lookup preserves fallbacks for unnamed entries, sanitized names in comparisons, input-domain validation and English and German units.

The schema-backed neutral fixture covers authored labels, ID fallbacks, missing targets and the global rotation. An independent SQLite lookup reproduced every selected label. The focused queue, preview and journal suite passed 4 tests and 62 assertions in `20270101T140559509Z-61628-mi2cxu`. The real simulation-plan test closure passed source admission in `20270101T140559508Z-61630-cx7y8t` at 1,228 active lines. The native bilingual and chooser-order regression has not run. No current browser timing claim is made.

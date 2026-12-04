# Snapshot watch notice

The digest snapshot watch supplied `used`, `changed` and `first` for both verdict variants. Both localized `verdict.valid` templates accept only `used`, so the strict text formatter refused the extra `changed` placeholder during a completed command's exit observation. The valid path now supplies only `used`; the void path supplies all three fields, matching the existing root-mode notice behavior.

A neutral fixture and focused watch regression exercise unchanged and changed snapshots, call the real English and German formatters, and compare emitted keys with Python's independent `string.Formatter` extraction and Ajv's closed-object validation. The active command's `unknown-placeholder:verdict.valid:changed` was the observed failing case. The managed targeted test passed with 22 assertions.

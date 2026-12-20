# Tooling Progress Schema

The process progress formatter referenced `tooling.releaseUnits` unconditionally while the captured progress policy lacked that field. Restored the bounded release-unit resource prefix, count format, and English and German labels in the policy. Existing source-closure formatting now runs through the same formatter without throwing.

The focused fixture test passed: four cases cover source closure, release-unit formatting, zero total and malformed counters. SQLite independently reads the neutral fixture expectations. The producer currently emits artifact counts; no release-unit producer was found.

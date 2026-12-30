# Validation and conflict localization

Typed validation and adjacency conflict generation now accept an explicit English or German locale. The existing functions delegate to English, preserving their previous messages, codes, severities, entity IDs and ordering. The localized functions are reexported from the inference module for the interactive report; raw authored values are not translated. A neutral fixture covers schema mismatch, empty title, missing reference and duplicate adjacency. Ajv and i18next validated the bilingual fixture (one Bun test, nine assertions, run 20261226T225433829Z-94474-1fxuuc). A Rust regression compares English wrappers and verifies matching diagnostic identity/order and German text; it was not run because heavy builds were excluded. The owning inference and test crates already declare semio-ui-locale.

## Interactive Checks result

Both the retained exchange command and direct app dispatch pass the invoking view to validation. A locale-aware run publishes the typed diagnostic text to the local Checks result. Headless validation keeps the same English result. The application regression clears a program title, executes each localized handler path and checks the resulting panel for the neutral fixture's warning. Rust source parsing passed under `20261226T230019678Z-15398-p9132q`. The mounted native regression still needs execution.

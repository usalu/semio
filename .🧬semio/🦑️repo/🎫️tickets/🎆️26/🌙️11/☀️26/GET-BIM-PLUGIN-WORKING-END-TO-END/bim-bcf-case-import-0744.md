# BCF import UUID case

The BCF reader preserves topic and comment UUID spelling. Existing model identifiers are indexed with `guid_of`, which lowercases UUIDs, but imported IDs and the parent lookup were compared verbatim. Consequently a valid uppercase UUID was treated as a new issue or comment; new comments could also reference the uppercase ID instead of the existing authored ID. The missing-component notice used the same inconsistent issue lookup.

The import handler canonicalizes all four lookup keys with `guid_of`; the authored incoming ID remains intact for a truly new record. The added BCF archive changes only GUID attribute case in the existing foreign fixture. The native completeness fixture imports the original, checks the uppercase repeat is rejected as nothing new, and checks a new comment on an existing issue links to its actual identifier.

AJV schema validation passed, run `20261230T074438005Z-55769-cahanh`. The ZIP fixture and UUID equality were independently checked with Python's UUID library and SQLite, run `20261230T074438141Z-55784-mkstx8`. These checks do not execute the Rust handler; the native fixture was added but not compiled or run because a competing native release job is active.

- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-issues/🦀️.rs`: `571659154bace77a3c01117c7136e4064726fa221feed3726ec7a48704d4858c`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⌨️completeness/🦀️.rs`: `a727d99605a39aee9c09de8ca13e8e24b6a4d9d7cd45f0faada2df36bdb289fe`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-issues/🧫️fixtures/uppercase.bcf`: `e08b4f9761ac8fb5c55c3189e60d13d32b2b85d755550b504a92c856cff538b8`

# IFC4 SQLite Argument String

Private delta e138c9275acbedc0a9cf78cb988be207c6c634f0c032f893d4b8d74ef6c79fbf follows the scoped argument cursor. It follows the original argument value relation, validates the string cell shape and absence of child relationships, claims the value once, and receives one UTF-8 character per paid turn. It transfers IfcValue::String once and verifies replay byte by byte. Text is limited to 1024 bytes in this stage.

The IfcOpenShell and SQLite oracle verify-ifc4-sqlite-argument-string.py passed for an IfcWall GlobalId and the corresponding ordinal-zero SQL string cell. The independent Rust fixture covers denial, retry, duplicate value claims and retirement; it was syntax-checked only. The registered decoder, general value variants and paid catalog preparation are outside this increment.

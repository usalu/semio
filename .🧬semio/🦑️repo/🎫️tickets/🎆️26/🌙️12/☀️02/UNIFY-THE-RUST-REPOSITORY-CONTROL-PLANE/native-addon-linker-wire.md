# Node Native Addon Linker Wire

The read-only Rust observer reconstructs the JSON object hashed by the Node addon planner. It reads the effective object members after JSON parsing, validates the linker on the selected platform, and serializes the retained members in Node’s order. The command and argument values stay in UTF-16 code units through validation. Well-formed pairs serialize as their Unicode characters and unpaired surrogates serialize as lowercase JSON escapes. Both become exact digest bytes.

The existing linker schema supplies the version, command maximum length, and argument count. As in the Node planner, the command and each argument share the text limit and reject C0 controls and DEL. The wire cap is 32,768 UTF-16 code units.

The neutral wire vectors check 29 cases, including exact SHA-256 key prefixes for nine valid inputs. The Node oracle uses the standard JSON, path, and crypto implementations and exercises the production planner on the host’s path family. The Rust suite uses both path families and checks serialization and the complete cache key. Both suites include seven boundary checks.

The two oracle tests passed on macOS under both Node and Bun. The `repo test-file` route ran locally after the remote content store declined the snapshot. The control-plane integration build passed all six Node native owner tests, including both new Rust linker tests.

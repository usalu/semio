# Linear result mutation semantic verbs

Frozen source `1fc2ce5f9b88` stringified operation names as semantic verbs. `begin`, `truncate`, and `unseal` are outside the approved command vocabulary and caused the three derive assertions. The live linear-result owner now supplies `start`, `remove`, and `restore` explicitly; `append`, `seal`, and `clear` remain unchanged. Mutation kind, record, wire identity and operation behavior are unchanged.

`linear-semantic-verbs-check.py` passed against the language-neutral JSON cases and independently checked Nest literal descriptors against the command vocabulary with SQLite. The 3D scan found no nonliteral descriptors and no unapproved literal verbs. A native Rust build was not run for this repair; the frozen source does not contain it.

# Portable weather byte custody

The requested preservation of original bytes is stronger than the previously documented canonical semantic fidelity. Stdio natural EPW decoding removes blank record lines and represents data-period counts as integers; encoding writes CRLF and reconstructs the count and headers. Therefore its EpwSnapshot alone cannot be the original-byte authority. It is suitable as a derived semantic projection only.

Energy currently persists a separate weather link, not an owned EPW source. The dormant imported-weather columns omit 20 record fields and must not be used as the authority. A coherent implementation requires a schema-defined owned byte source with bounded receiving and retirement, an atomic replacement operation and inverse, native genesis and carrier support, and equivalent Pack, JSON, and SQLite persistence before the editor or solver consumes it. A link-to-owned replacement must bind the captured bytes and identity to the resolved authored pin; the existing synchronous export cannot safely resolve an external head. The existing warning remains appropriate until these paths are implemented and tested.

No product code was changed and no durable capture or EPW round-trip test was run in this investigation. The Python inspection command was cancelled while waiting for host memory capacity; read-only source inspection used the repo tool registry and the available search fallback.

## Accepted fidelity and station identity

The task owner confirmed canonical EPW fidelity is the accepted release objective; original line ending and blank-byte preservation is not a requirement. The owned source must retain all eight headers and all 35 lexical fields.

Station identity previously compared only the target URI. The station task now retains the entire authored serialized link, including pin and role, for both the read and transient result. The reducer discards a late answer after the active link changes. A language-neutral fixture covers unchanged, different artifact, checkpoint and role. Lodash deep equality independently agrees with all four expected results (repo run 20261227T155847532Z-48599-r7x69l). The focused Rust test was cancelled while waiting for repository admission and produced no build or test verdict. Portable EPW capture remains open.

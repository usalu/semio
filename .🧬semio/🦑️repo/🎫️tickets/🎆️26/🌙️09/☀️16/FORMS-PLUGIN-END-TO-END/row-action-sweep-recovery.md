# Row action sweep recovery

Signed fleet reads from g1-server and g1-m21 (20261227T042657898Z-81527-awx4ic and 20261227T042657896Z-81528-hjdfgt) agreed on both Rust modules and the contract module’s required test child. Both parent importer hashes also matched the local files exactly. The three missing files were restored create-only, verifying SHA-256 (20261227T042716301Z-82751-xy9aip).

A rustfmt syntax check was cancelled while waiting for machine capacity (20261227T042726996Z-83199-pcjyno); no compiler or behavior test ran.

All three restored files passed independent web-tree-sitter Rust syntax parsing (20261227T042839898Z-85319-nb3t81). This is not a native compilation or behavior test.

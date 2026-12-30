# Issued Cargo lock entry

The authored project 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/📋️project.json declares @semio-tech/cargo-workspaces:locks-refresh. It executes repo ./📜️script.ts locks with forwardAllArgs true. The plan invocation is repo run @semio-tech/cargo-workspaces:locks-refresh --exclude-dependencies -- --manifest <Cargo.toml> --plan; omitting --plan performs the refresh. The task runner supplies the issued parent, but the route still enters graph planning and was not executed in this investigation.

The script footer receives an existing Script process invocation and does not open a direct root birth. A read-only repo tools exec --light Bun probe found no SEMIO_SCRIPT_PROCESS_INVOCATION (receipt 20261227T110614015Z-69402-u01k6g). No bounded direct CLI route through this footer was established and no routing verifier was changed.

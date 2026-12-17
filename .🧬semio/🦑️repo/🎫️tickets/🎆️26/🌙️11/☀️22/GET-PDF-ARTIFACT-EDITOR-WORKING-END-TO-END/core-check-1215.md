# PDF Component Check (2026-12-15)

Started `repo cargo --configuration=prototype --store=shared -- check -p semio-hub-stdio-pdf-component --lib --message-format short` through repo MCP. It did not reach Cargo: capacity status showed the request waiting for 7,910 MiB minimum, with a 6,836 MiB unit peak, while graph and repo installation grants occupied the host. It also stood ahead of the playground MCP staging and ordered-map regression in the queue. Cancelled the waiting request to let those tasks proceed. No PDF compilation result was produced; retry after capacity is available and investigate the peak forecast if it remains too large.

The ordered-map test is already running separately. The `repo test-rust` tool requires a crate-qualified path, as used in that run: `semio-plugin-plugin-program::surface_context::tests::original_close_retires_the_parked_command_view_cache_before_the_registry_drops`.

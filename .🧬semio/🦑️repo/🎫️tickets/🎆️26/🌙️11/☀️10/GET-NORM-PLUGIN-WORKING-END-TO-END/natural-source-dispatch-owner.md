# Natural source dispatch owner

Base WASI capture `396e` failed because the instance-dispatch crate referenced `semio_plugin_decl_tool_records::NATURAL_SOURCE_TOOL_ID` without that direct dependency. The already-linked `semio_plugin_decl_app::tool_contract` publicly exports the natural-source route ID used by reserved ingress and editor dispatch. The producer now uses that existing export, with no new constant, manifest or lock edge. The tool-records registration also currently contains an independently authored equal literal; this repair does not modify that separate contract. No Cargo build was run.

The optional held exact issuer test was attempted with a ticket-local Bun preload mapping to lock-pinned isolated packages, but the actual `repo tools exec` Bun test runner still refused `fast-glob`; a ticket-only probe reproduced the same resolution failure. No live dependency tree or issuer was mocked; the issuer test remains unrun.

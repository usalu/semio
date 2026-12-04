# Native Conformance and Benchmark Queries

## Command routing

The Rust entrypoint answers `repo conformance list`, `repo conformance plan`, and `repo bench list` before looking for a build backend. The query module reads the authored conformance scenarios, backend registry, and benchmark objectives. It uses the native launcher's language resolver, including macOS and Windows locale fallback, and preserves the existing locale, backend, worker, and graph-policy selections. Execution commands, explicit service options, opaque argument tails, and requests outside the native parser keep the existing command route.

## Output verification

The TypeScript parser and renderers produced shared SHA-256 vectors for both languages, filtered and default conformance plans, the localized benchmark tables, and declaration-order benchmark JSON. The Rust query test matched those bytes across all eight model cases and preserved handoff for 13 other requests. The compiled `repo` binary matched all seven explicit-environment cases from outside the checkout.

The Codex MCP profile executed `conformance_plan` as a task over the compiled binary's stdio connection. Its structured output contained the native plan, exit code zero, and the task ID in the related-task metadata. Polling confirmed the task completed.

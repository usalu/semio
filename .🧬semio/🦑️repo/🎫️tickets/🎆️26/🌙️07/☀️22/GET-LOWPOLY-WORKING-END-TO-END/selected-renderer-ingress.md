# Selected renderer ingress

The Vite configuration and dev boot referenced a missing selected-renderer router and virtual module. The router now maps WGPU to its entry and the existing default to React. Each entry imports only its own renderer and preserves the prior boot and disposal behavior. React also receives the current site's navigation and both product host ports, `formatCatalog` and `samples`. A referenced ambient declaration describes the virtual module.

The neutral routing fixture and schema are checked by Ajv in a focused Bun test. That suite passes two tests and 13 assertions, including entry separation and forwarding checks. A repository typecheck waited for capacity and was cancelled during snapshot capture to avoid contention; no typecheck, browser, or full build result is claimed.

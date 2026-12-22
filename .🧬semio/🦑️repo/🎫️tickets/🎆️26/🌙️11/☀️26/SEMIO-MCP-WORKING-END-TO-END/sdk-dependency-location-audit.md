# SDK dependency location audit

The root `package.json:162` and `bun.lock:32,4863–4864` pin `@modelcontextprotocol/sdk` to 1.32.1. The earlier real SDK stack loaded from `.cache/b/d/m/j/2284918eb79014cc363f/node_modules/@modelcontextprotocol/sdk`; at this audit that package path, the root package path and the ticket package path were absent. This is a point-in-time check and says nothing about the owner's subsequent restoration.

The supported root-only owner command is `repo dependencies sync --scope .`, which uses the locked root owner and selected dependency closure; the launcher itself uses unscoped `repo dependencies ensure`. The broader documented route is `repo dependencies sync --all`. Prior root-scope sync `20261220T150126407Z-58075-pkyt58` restored the dependency modules and allowed both official Node SDK transports to load. No installation was modified in this audit.

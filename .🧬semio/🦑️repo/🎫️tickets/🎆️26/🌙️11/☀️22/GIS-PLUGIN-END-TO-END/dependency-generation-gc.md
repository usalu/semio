# Dependency generation GC leaves dangling provider links

## Cause
- `readDependencyConsumerPinsV1` closed provider links (generation `A` aliasing into `B`) only for generations that registered consumers pin. Generations kept for any other reason (current pointer, hold, live process, not yet due, retained) had no closure, so their providers (here `2c23…`) were retired once aged.
- `danglingDependencyEntryV1` looked only at top-level entries of `node_modules`. A dangling `@types/react-dom` sits one level down, so `ensure` saw a whole binding while `requirePinnedWorkspaceBindingsV1` failed with `ENOENT lstat`.

## Fix
- `♻️collection/🟦️.ts`: `keepProviderGenerationsV1` removes from the planned retirements every generation that any staying generation links into, transitively (scope folders included). Applies to plan, dry run, inspection and collection.
- `danglingDependencyEntryV1` now also checks children of scope folders and is bounded (65536 entries).
- New `unbindUnresolvedDependencyLinksV1`: unbinds recorded consumer links whose `node_modules` holds an unresolved entry; `repairDependencyLinksV1` (`repo dependencies ensure`) runs it after the existing dangling-link repair, so the producer relinks to a whole generation.

## Tests (failing first, now green)
`♻️collection/🧪️tests/🟦️.ts`: provider of a current generation survives transitively through `@types`; scoped dangling entry is found and an unresolved consumer link is unbound once, then idempotent. Consumers and collection suites: 35 pass.
Not covered: the Dec 8 state of `🌎️hub` was not repaired here; run `repo dependencies ensure` or `sync --scope 🌎️hub`.

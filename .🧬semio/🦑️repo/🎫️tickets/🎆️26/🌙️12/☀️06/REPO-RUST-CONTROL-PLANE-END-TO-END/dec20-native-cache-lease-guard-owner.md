# Native Cache Lease Guard Ownership

Retained release check `20261220T112747078Z-49617-8xgh7o` failed resolving the obsolete module qualification of the cache lease refusal. The live cache-status source initially matched retained cut `3cc6036bf256` at digest prefix `6221049689c2b37d`. The top-level CLI binary also contained that stale qualification and had not been reached by the earlier library failure.

Both existing entry points now call the single refusal predicate owned by `repo_cli::entrypoint`. The catalogue dispatches the native cache handler directly, so keeping the handler's own early refusal preserves the boundary for in-process callers as well as binary invocation. The private current `cache cargo-unit-hashes-lease` spelling continues through the native Cargo unit-hash lease owner, including its JSONL admission and lifecycle. The two-line fix changes only function resolution and adds no legacy route, lease implementation or compatibility alias.

| Source | Retained digest prefix | Live digest prefix |
| --- | --- | --- |
| Native cache handler | `6221049689c2b37d` | `c9b34ca8f72bf6a4` |
| Repo CLI binary entry | `5c2d83a5119cb098` | `665f011f43d010ff` |

Pinned rustfmt parsed both live files. An independent Python check loaded the authored operation catalogue, verified the registered cache handler, checked refusal ordering in both mounted sources and confirmed delegation to `unit_hashes::lease::serve`. The existing TypeScript fake-child lease protocol suite passed 4 tests and 20 assertions. The native focused source fixtures still exercise direct refusal and the public/private spelling boundary. Native compilation and execution of those fixtures were outside this check. No real lease, compiler or installer was started.

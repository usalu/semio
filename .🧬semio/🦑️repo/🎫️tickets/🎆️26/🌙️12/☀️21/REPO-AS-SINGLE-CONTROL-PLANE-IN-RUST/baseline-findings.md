# Baseline: repo as the single control plane (2026-12-21, macOS host, 16 GiB)

Related open work: [REPO-RUST-CONTROL-PLANE-END-TO-END](../../☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/ts-daemon-deletion-plan.md), [UNIFY-THE-RUST-REPOSITORY-CONTROL-PLANE](../../☀️02/UNIFY-THE-RUST-REPOSITORY-CONTROL-PLANE/control-plane.md).

## Dispatch

- `~/.local/bin/repo` is the 1.4 MB Rust dispatcher (`⌨️cli/🚦️dispatcher/🦀️.rs`); it `exec`s the installed 80 MB frontend of the active generation.
- Verb routing: `⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs` `plan_with`; catalogue `⌨️cli/🧭️repo-cli/🌳️command-tree/root.json`.
- Native Rust: mcp, dashboard, ticket/goal/todo/blocker, session, claim, leases, doctor, fleet, cache, capacity, scheduler, serve, tools, limits, graph, show, inputs, typecheck, test-file, test-rust.
- Still TypeScript (bun via `⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs`): `repo` build operations, `test`, `verify`, `dev`, `components`, `bench` plugins, `policy`; and the TS replica engine (`🔁️replica/🟦️.ts`) with CLI operations without a Rust twin.

## Startup (`--help`, warm)

Every verb 13 to 32 ms except `dev` (130 to 540 ms, bun) and `verify` (220 to 390 ms).

## Read-only queries (min of 3, warm)

| query | latency | result |
| --- | --- | --- |
| show projects / show targets / graph | 135 ms to 1.9 s | **fails**: pinned graph read refused, partition image `rust` missing |
| service host status | 280 ms | fails: no graph service running |
| fleet status | 3.2 to 5.6 s | ok, 7 of 16 readers time out at 0.4 s |
| capacity status | 2.3 to 4.0 s | ok |
| scheduler status | 1.3 s | ok |
| leases status | 1.1 s | ok |
| blocker list | 0.4 s | ok |
| ticket list | 0.1 to 1.5 s | ok |
| session / tools / cache / serve / goal | 20 to 130 ms | ok |
| limits --all | 60 s | fails |
| doctor | 14.5 s | ok, but does not report the missing `rust` image that breaks every graph query |

## Host

22.3 GiB free against a 22.8 GiB floor; doctor lists about 6.5 GB of superseded dependency generations (collected by `repo cache gc`).

## Priorities

1. Graph queries must answer on this host (regression: refusal on missing `rust` partition image) and doctor must name the cause.
2. Status verbs that feed the dashboard (fleet, capacity, scheduler, leases) must answer under 200 ms.
3. Port the remaining bun-backed verbs, starting with `dev` and `verify` front startup.

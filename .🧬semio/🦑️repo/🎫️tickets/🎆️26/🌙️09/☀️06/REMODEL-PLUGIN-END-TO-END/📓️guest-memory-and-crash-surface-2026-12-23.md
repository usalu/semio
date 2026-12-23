# Guest memory grant and the trapped-plugin surface — 2026-12-23

## Memory grant

The link maximum stays 512 MiB, so no wasm unit is rebuilt for a flag and other plugins keep 512 MiB. `🩹️guest-memory-2gib.patch` (linker change) is rejected and must not be applied.

| Step | Where |
| --- | --- |
| Declaration | `QuotaSchema.memoryBytes` (wanted) and the new `minimumMemoryBytes`; remodel declares 2 GiB and 512 MiB (`🌎️hub/🧩️compositions/📸️remodel`) |
| Grant | `⏱️trace/🧮️memory/🎚️grant`: wanted or 512 MiB, capped desktop 2 GiB, tablet 1 GiB, mobile 512 MiB; refused below the minimum |
| Host (browser) | `ActivationRegistry.memoryGrantFor`, device class from the screen width; sent with `activate` |
| Module | the shard worker writes the grant as the maximum of each core memory before compiling (up or down) |
| Guest | gets the grant as the `memoryBytes` quota of `instance-open`; 85 % refusal and 60 % install-peak use it |
| Native hosts | MCP host passes no `memoryBytes`, so a native guest keeps 512 MiB |

### Verified

- Grant laws (`bun test`, 4 pass): a module linked at 512 MiB grows past it under a 1 GiB grant and is refused at 512 MiB and below.
- Guest ceilings: the module compiled alone with `rustc` and a harness in both directions. `repo test-rust` could not get a lane (about 4 GiB needed).
- Browser, 00:32 component, only the maximum raised to 2 GiB (temporary edit of `pg`, restored): the 42-frame video that traps at "Matching features (3/11)" ran to "Preparing the result (11/11)", 57269 mesh vertices, no trap. Completion and Finalize were not observed. That component's guest still refuses cold loads at 85 % of 512 MiB.
- TS suites: kernel package assets, components and extensions pass; plugin-runtime suite 159 of 161, the same 2 failures before and after (request identity decoding; Wgpu archive cancellation).

### Not verified, not done

- No Rust build of `QuotaSchema`, the event dispatch, the MCP host or the remodel declaration.
- Native wasmtime hosts grant nothing yet: it needs a rewrite of the core module inside the component, a per-plugin `BudgetLimiter` and a larger pooling `max_memory_size`.
- Plugins registered from a build-time catalog (`registerCatalog`) carry no declaration; the descriptor path of the renderer does.
- Full typecheck: `repo typecheck` gave up on a generated input after 300 s; a name-only check of the touched files is clean.

## Trapped plugin

Cause: the shard client reports a `trap` message to `onActorTrap`, which the React shell set to a no-op, and the shard worker posted `trap` only for a missing JSPI.

Fix: `🪤️guest-trap` recognizes `WebAssembly.RuntimeError` and the worker posts `trap` once per actor; `actor-trap.ts` keeps the trapped plugin and restarts its shard; the shell marks it crashed, shows `PluginRecoveryPanel` (en, de) and drops the dead plugin's panel bodies.

Verified live with the real trap in en and de: panel appears, "Restart plugin" / "Plugin neu starten" brings a fresh instance, no run shown as running.

Open: imported media are gone after the restart because this playground persists nothing (a page reload loses them too); the raw toast `actor.poll.failed` still appears; a trapped extension and the wgpu shell have no equivalent.

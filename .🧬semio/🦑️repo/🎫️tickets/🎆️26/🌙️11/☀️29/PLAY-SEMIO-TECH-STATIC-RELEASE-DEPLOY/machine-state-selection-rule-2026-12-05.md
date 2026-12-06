# Machine-State Selection Rule (2026-12-05)

The design for how every process on a machine picks the same state directory. It follows the relocation break in [machine-state-relocation-break-2026-12-05.md](machine-state-relocation-break-2026-12-05.md).

## Current resolvers (live)

| Implementation | Where | Rule today |
|---|---|---|
| TS | `🏠️machine-state/🟦️.ts` `machinePathV1` | declaration only |
| TS door | `🚪️door/📜️script.ts:9` `machineStateDeclareV1` | declaration → provisioned → protected default, written into `process.env` for the children |
| Go launcher | `🧭️workspace-root/🐹️.go` `MachinePath` | declaration → provisioned → protected default, recomputed on every call |
| Rust | `🏠️machine-state/🦀️.rs` `declared`/`path`, `🧰️tools`, `🏃️script-runtime`, `🔖️version`, `📊️fleet` | declaration only |
| mjs | `🚀️launcher/📥️install/🔗️workspace.mjs`, `🧊️runtime.mjs`, resident `📍️endpoint/🏠️host` | declaration only |

The rule therefore differs by entry point. A daemon started through the door inherits the declared variable. A daemon started directly (the Rust dashboard and fleet daemon, a resident host that reloads, the replica supervisor) resolves on its own and, on a fresh protected checkout, takes `<checkout>/.cache` while door children take `~/Library/Caches/semio/state/<id>`. The leases, the capacity gate and the warden would then split across two roots.

## Rule

There is one pure resolution, specified in the schema and implemented in each language:

1. **Declaration:** if the machine declares `SEMIO_MACHINE_STATE_DIRECTORY` (absolute, at most 120 characters), use it. It is never overridden.
2. **Provisioned:** if `<checkout>/.cache/b` (`Protection.provisioned`) is a real directory, the checkout keeps its own `.cache`. Nothing moves about 180 GB of images, stores and leases, and a second copy does not fit.
3. **Protected:** if the canonical checkout is in a protected folder (`Protection`), use `~/Library/Caches/semio/state/<sha256[:8]>`.
4. **Otherwise:** use `<checkout>/.cache`.

The choice between an explicit per-machine declaration file and detection: detection wins. A declaration file would itself be machine state that has to live somewhere before the state root is known, and a checkout replicated to 50+ machines cannot carry a per-machine file without excluding it from replication. The environment variable remains the explicit override. The provisioned check is a single `lstat` and is deterministic for the lifetime of a machine's state: `b` is created once by provisioning and removed only by a full reset.

## Making every process agree

- The schema gains `Resolution` vectors in `🧪️tests/🧫️fixtures/routing.json`. Each vector gives a declaration, a platform, a home, a checkout, the provisioned entries and the expected root. TS, Go, Rust and the Python oracle all run the same vectors.
- Each implementation exposes `resolve(root, env, platform, home)` with the four steps above. Every path helper (`machinePathV1`, Go `MachinePath`, Rust `path`, the mjs helpers) calls it instead of reading only the declaration.
- Each long-lived daemon (graph service, resident host, warden loop, replica supervisor, dashboard daemon) resolves once at start and writes the result into its own environment before it spawns children, as the door already does. A reload resolves again with the same inputs, so it cannot diverge.
- The door keeps the exec probe for protected state roots.

## Status

- Steps 1–3 are live in TS (door) and Go (`machineStateProvisionedV1`, `machineStateProvisioned`), with the fixture `provisioned` cases and the Python oracle passing.
- The Rust and mjs resolvers and the shared `Resolution` vectors are still to do. This is a stage to build and land after the release (runbook step 9). It must not land while a release compiles.

# The guest never records its memory grant

For the framework owners. Patch: `memory-grant-on-live.patch` in this folder (`patch -p1 -d <repo>`), independent of the tile work. Dry-run on live passes. Nothing was compiled or run.

## Wrong

Paths are under `🧰️framework`; `P` = `🛍️products/💻️os/🔨️modules/🔌️plugin`.

- `🔨️modules/⏱️trace/🧮️memory/🦀️.rs:38` `grant_guest_linear_memory` has no caller outside its own tests.
- Same file, line 34: the recorded grant therefore stays `GUEST_LINEAR_MEMORY_MAXIMUM_BYTES` (512 MiB, line 19).
- `P/⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs:44` receives `quotas` on `InstanceOpen` and stores them (line 54 ff.) without recording `memory_bytes`.
- The host side works: `🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts:216` computes the grant and `P/../📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts:141-144` sends it.

Effect: the refusal and install-peak ceilings (lines 55-62) and `guest_linear_memory_percent` are computed from 512 MiB, whatever the module may really grow to. A larger grant is never used by guest code that checks them. A smaller grant would let the guest run into a trap before it refuses.

## Who is affected

- **No plugin on live asks for more than 512 MiB.** All 49 descriptors found with a `quotas` field (`🌎️hub/🧩️compositions/**/🔣️.json` and plugin `🛂️*.json`) have it empty. No Rust source under `✏️s` sets a memory quota. So there is no user-visible change today.
- Raster will be: the pending tile work (`/private/tmp/l3`) sets `"quotas": { "memoryBytes": 2147483648 }` in `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` (live line 7765: `{}`). Desktop grants 2 GiB, tablet 1 GiB, mobile 512 MiB. Without this correction raster believes 512 MiB.

## Fix

One line in the `if fresh` branch of the `InstanceOpen` arm, before `quotas` is moved into the instance metadata:

```rust
semio_framework_trace::grant_guest_linear_memory(quotas.memory_bytes);
```

`None` leaves the 512 MiB default. The crate already depends on `semio-framework-trace`.

Test: `reactor_native_lifecycle_open_records_the_guest_memory_grant` in `P/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6-x/🦀️.rs` (run by `🧷️companions/🔧️tests-11-2`). It opens an instance with the `grantedBytes` of the shared wire fixture (`🎚️grant/🧫️fixtures/🪢️wire.json`, also used by the TypeScript grant test) and reads the recorded grant back. Without the line it reads 512 MiB.

## Crate limits (262,144 bytes, 32 files, 4,000 lines)

Measured with a script that follows `mod`/`#[path]`/`include!`, not with `repo`; before the patch.

| Target | Bytes | Files | Lines | Patch adds |
|---|---|---|---|---|
| reactor-turn lib | 245,501 | 20 | 2,614 | 91 bytes, 1 line: stays under |
| reactor-turn lib-test | 281,792 | 30 | 3,137 | the same: **already over on bytes** |
| tests-11-2 lib-test | 218,528 | 10 | 2,126 | about 2.3 kB, 25 lines: stays under |

The tests-11-2 figure may be low (the script does not see every module form).

## Unverified

- Compile and test run. In particular: that the test's poll runs on the test's thread (the grant is a thread-local).
- **Native hosts** are settled by the second patch below. Not covered: an engine configured below 512 MiB (`from_isolated_arg` can) with a plugin that declares nothing; no caller doing that for guests was found.
- `Event::QuotaChanged` and a restore from checkpoint without `InstanceOpen` do not record a grant; whether either can carry a different one was not checked.
- The wgpu renderer's kernel pool opens with default quotas, so it grants nothing; not checked further.

## Second patch: a native host never tells a guest more than it gives

`memory-grant-native-cap-on-live.patch`, independent of the first; applied in `/private/tmp/l3`, dry-run on live passes, not compiled.

- Wrong: `🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🧩️instances/🦀️.rs:131` passed the descriptor's `quotas` unchanged. A native host neither raises the linked 512 MiB maximum nor the store limiter.
- Fix: `semio_plugin_host::native_instance_quotas` caps `memory_bytes` at `GUEST_LINEAR_MEMORY_MAXIMUM_BYTES`; line 131 uses it. `semio-framework-trace` moves from dev-dependency to dependency of `semio-plugin-host` (`Cargo.lock` needs no change).
- Other native hosts: the activation path strips `memory_bytes`; `🏃️run/🧠️wasmtime-node-host` and the wgpu kernel pool send default quotas. None can over-state at the default engine size.
- Test: `an_opened_guest_is_never_told_more_memory_than_a_native_host_gives` with rows in `🧩️instances/🧪️tests/🔣️.json`. It covers the cap function, not the call at line 131.
- Crate limits: the plugin host and the MCP plugin runtime (which holds the test) stay under.

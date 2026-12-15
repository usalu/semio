# 📈️ Progress: Semio MCP End to End (2026-12-14, 17:00)

## Where things stand

The semio MCP does not work end to end yet. Everything outside note editing, gis inference and the UI shell passes. The remaining failures are known, and fixes for most of them are written and waiting to be built.

| Flow | Last result | Notes |
|---|---|---|
| surface, gaps, artifact-id, framework, hub-folder-refusal, smoke, gis-create-stall, note-create | PASS | Stable since 12-13 |
| validate | 3/4 | The `artifact_export` call fails with "scalar result is not frozen". The fix is written and its law test passes, but it is not built yet. |
| note-export | 1/2 | Same cause as validate. |
| note-actions | 10/26 | The first failure is the frozen-scalar refusal. Every later call on the same note then fails with "instance retirement: previous instance retains its original Source". The cause of that stuck close is not established: the poll session retires cleanly in a new test. A channel change, not yet compiled, retries the discard and makes the error name the real cleanup failure. One `resources/read` call returning NOT_FOUND is not investigated. |
| framework-capability, e2e-fast, e2e | Not rerun yet | They need the new gateway and gis component. Before today they stood at e2e-fast 36/39 and e2e 47/66. |
| ui-shell | 0/20 | Needs a live React shell plus the built-in browser. Not started. |

## What is running now (16:58)

- **gis component rebuild** (`gis-c43-1`): carries the inference registration fix. It has compiled 832 units and uses about one core.
- **Gateway rebuild** (`gw-build-c47`): carries the frozen-scalar fix (interpreter call and unit) and the retirement/discard fix in the plugin artifact channel. It is waiting for memory, because only about 200 MB is free above the floor.
- **chain11** runs framework-capability, e2e-fast and e2e after gis. **chain12** then reruns validate, note-actions, note-export, framework-capability, e2e-fast and e2e on the new gateway.
- **🛡️stale-guard:** re-restores three gateway-critical files whenever stale replica copies revert them. It has restored nothing so far, which is good.

## When I expect to finish

- **About 18:00–18:30:** gis plus the gateway build (roughly 40–60 min each, overlapping), then about 30 min of flows.
- **Possibly later:** the frozen-scalar fix makes the guest's real input-admission refusal visible for the first time. That will probably show one more guest-side bug in note export. If it is in the note guest, the note component needs a rebuild (about 60 min).
- **ui-shell:** about 1–1.5 h more. The playground shell build takes around 40 min, then the flow is driven through the browser.
- **Realistic full green, including ui-shell:** this evening, if no new stale overwrites land.

## Problems hit today, and fixes

Today's time went mostly to infrastructure, not to semio MCP logic.

### Tooling and fleet (fixed and promoted)

1. **Compiler admission livelock:** a growth request's own parent grant counted against "alone". Fixed on the TS side (`lendHostLaneV1`). The Rust `lend_lane` fix is written but needs a `repo-mcp:install` reinstall.
2. **Native image journal:** funded siblings were written with relative paths. The codec was fixed and the local journal repaired.
3. **Concurrent sibling detach:** busy detaches now retry with back-off.
4. **Rust image headroom race:** added a 256 MiB admission margin and a relieve hook.
5. **In-place grow detached the live rust image:** cargo users don't hold the image lease. A holder check now runs before the detach, and a busy detach maps to "held" instead of failing the build.
6. **`repo test-rust` refused Cargo:** its nested call launched the portable launcher instead of the native binary. Fixed, with a test.
7. **Missing `NativeImageGrowBusyV1` re-export** in the package facade, which blocked promotion.
8. **Lost tempfail exports** after a peer rewrite. Reconstructed, then superseded by the peer's coherent rewrite at 11:01.

### Stale replica overwrites (root cause found; the replica fix is not mine)

Retired machines g1-m12 and g1-m15 were brought back at 12:13. They republished old copies stamped with fresh hlcs, and g1-server kept re-asserting old files. The receiver decides "older copy versus edit" by comparing hlc with mtime, so the stale copies won. The resulting reverts broke the gateway build five times:

- `ArtifactPack::decode_pack_from_source`, reverted twice (12:05 and 14:38).
- The archive-load paged-parent split (HEAD~1 versus HEAD).
- The `sceneOverlayLaneWire` re-export.
- A duplicate `CargoAdmissionTempfailEvidenceV1` schema key.
- The grow-busy handling in maintenance.
- `requireTestToolV1` in the snapshot tests.

All were restored and the replica owner was notified in `coordination.md`. Details are in `🔎️stale-bulk-write-1219-2026-12-14.md`.

### Semio MCP logic (fixed; build pending, see above)

- **Archive-load hydration starvation:** progress now counts hydration steps. The note component was rebuilt.
- **gis inference service registration:** services declared through `.artifact(...)` and `contributes` now reach the global registry. The gis rebuild is running.
- **Poll receipt and input handback for guest `Failure`:** in the gateway since 15:47.
- **Frozen-scalar escrow for actor-failure services:** the gateway build is pending.
- **Instance discard retry and surfaced cause:** the gateway build is pending.
- **xlsx phantom modules and sourcing workspace split:** done earlier today.

## What I anticipate

- **Next export failure:** one more guest-side cause will surface once the frozen-scalar refusal is gone, so expect a note rebuild.
- **e2e cancel case:** the cancelled job stuck at "opening-guest" will likely clear with the retirement fix. If not, it is next.
- **More stale reverts:** possible until the replica owner ships the older-copy verdict. The guard covers the three files I know about.
- **Memory:** the 16 GiB host is the bottleneck. A gateway build and a component build together starve each other for graph-slice memory.

## Resource use

- **Memory:** saturated. Two Rust builds run at once, and the gate shows about 200 MB free above the 3.3 GB floor. Adding more parallel builds would only make them refuse each other. Earlier, a concurrent `cargo check` and a component build deadlocked on memory, so I serialized critical-path work on purpose.
- **CPU:** under-used, at load ~3.5 of 10+ cores. The memory gate, not the CPU, limits parallelism, and a single component build runs about one unit at a time.
- **Agents:** five Sonnet fix agents finished today: archive-load, gis registration, export poll, retirement, and test-rust. Two more did the stale audit and the tempfail restore. None is running right now, because every open item is waiting on a build. I don't spawn exploratory agents that would compete for build memory.
- **Fleet:** I don't offload builds to other machines. The fleet is the source of the stale overwrites, and remote execution was not reliable today.

## Clean long-term solutions for development speed

1. **Fix the replica's older-copy verdict at the root.** Compare content lineage (base hash, or the version vector of the put) instead of hlc versus mtime. Refuse a put whose base equals the local head when its content is not a descendant. Quarantine machines that come back from retirement as read-only until they have resynced. This one bug cost about 4 hours today.
2. **Build sealed source snapshots.** Every build should read one immutable snapshot of its inputs, and promotion should happen only from a snapshot that typechecks and compiles. A peer write mid-build then never yields a half-old tree. The infrastructure exists, but Rust builds still read the live tree.
3. **Gate every promotion and every replicated write on a fast "does the gateway crate graph compile" check,** using incremental `cargo check` of the affected crates. Mixed-commit E0061 and E0599 errors would be caught in minutes, not at the end of a 40-minute build.
4. **Make memory admission plan-aware.** Reserve per build type and serialize the rest automatically: run one heavy Rust build at a time and queue the others, instead of letting two builds each hold half and refuse each other until a 120 s tempfail. Expose a single "build queue" agents submit to.
5. **Share compiled units across the fleet in fact.** Today the "stage cache 0 fleet hits" means every machine recompiles the same ~1000 units. A working content-addressed fleet cache would cut component builds from about 60 min to a few minutes.
6. **Hot-reload guest components and the gateway in a dev mode.** Most of today's fixes needed a 40–60 min rebuild to verify one line. An incremental dev gateway that relinks only the changed crates, plus WASM component hot-swap, would shorten the loop to a few minutes.
7. **Write flow-level tests as cargo integration tests** that drive the gateway in-process, rather than spawning the built binary. Fixes could then be verified with `cargo test`, without the full build, publish and flow cycle.
8. **Keep one canonical per-agent status board** (machine-readable: claims, running builds, last green snapshot) instead of free-form `coordination.md`. Agents would then see who owns which file and avoid stale overwrites.

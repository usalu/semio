# Runtime proof of the `norm` group (2026-12-29)

## Level reached

None of the three requested levels (a: full `--mounted-norm`, b: Hub + React, c: six wasm components in the plugin host). No Norm component wasm could be built on this Mac.

What is proven is one level below (c): the six committed descriptors (real Norm manifests, no component code) are loaded, reloaded and unloaded in the real `PluginGraph` and `AppRouter` of the plugin host, in one running process. No document is involved and no wasm is executed.

```
SEMIO_COMPONENT_GROUP='🌎️hub/🧩️compositions/📕️norm/🧪️tests/♻️group-lifecycle/🔣️.json' \
repo cargo --store=shared --configuration=prototype -- test --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🏛️guest-laws/📦️packages/🦀️rust/Cargo.toml' --lib -- --ignored a_component_group_routes
```

Exit 0, `a_component_group_routes_load_reload_and_unload_from_its_committed_descriptors ... ok` (1 passed, 39 filtered). Passed assertions, per member of the group:

- the committed JSON (read by serde_json) decodes to a `PackageDescriptor` with the listed plugin id and the tag `norm`;
- load: registered in the graph, every declared app routed for its dialect and role;
- unload of one member: gone from graph and router, the five others stay registered and routed; load again restores it;
- unload all: the graph's load order is empty; load all again: six members.

## Attempts at the higher levels

1. `repo run os-hub:live-trusted-catalog-check --configuration=release -- --mounted-norm --browser-executable="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"`
   - run `20261229T063810639Z-60283-ymm8if`, exit 1: graph service could not start (seeded launcher runtime absent after the tools partition was reborn; fixed by restoring it, see below);
   - run `20261229T064007877Z-62893-syk0dx`, exit 1: `typescript-compiler-absent`. The dependencies partition `.cache/b/d` had been removed between 06:59 and 07:40 (disk below the soft watermark; I ran no cache gc and did not identify the remover). `repo dependencies sync` would download packages, so I did not run it. A root `node_modules` exists again at 09:25 (not by me); no rerun, because of 2.
2. Six components: `repo cargo --store=shared --configuration=prototype -- build --manifest-path 🌎️hub/Cargo.toml --target wasm32-wasip2 -p semio-hub-norm-{energy,product-data,eurocode,eurocode-ground,eurocode-structural,eurocode-materials}-component`
   - all dependency units compiled; each of the six final `cdylib` units asks for about 6144 MB and the host could provide 3.4-3.8 GB beside the 2457 MB floor. Four admission rounds of five minutes each were refused, the fleet built none of them. I stopped my own build (exit by SIGINT) after about 98 minutes.
   - (a) and (b) need these components as well (the Hub publishes them), in release.

## Ready to run once components exist

`a_component_group_loads_reloads_and_unloads_while_a_document_stays_open` (same test target, compiles, not run): needs `SEMIO_COMPONENT_GROUP` as above and `SEMIO_COMPONENT_GROUP_DIST=<folder of the six .wasm>`; select it with `-- --ignored a_component_group_loads`. It describes every component and compares pack and JSON with the committed pair, compiles them in Wasmtime, opens a `norm-eurocode` document and instance, reloads every other member beside it, reloads the owner with checkpoint/restore, unloads and reloads the whole group.

It needs a machine with about 6 GB free for one unit above the floor (a fleet worker, or this Mac with the other agents and the replica's builds idle).

## Fixed blocker: tools partition could not be born

Cause: `.cache/b/t` had no image; the boot shim restored the seeded runtime into the bare mount point and the fleet replica runs from it (pid 2963). The partition birth moves the partition aside, and the guard counted the mapped program (`txt`) as somebody working in it, so every `repo run` refused.

Fix: a mover that only renames on the same volume (`relocating`) is no longer held by a process whose only tie is executing a self-contained runtime `bun/<digest>/bun` from the partition. Open files, a working directory, locks, leases and any other program still hold. Deletion decisions are unchanged. The partition was then born; pid 2963 was not touched.

Follow-up defect: after the birth the new image lacks the seeded runtime, and the installed seed launcher (Dec 7) has no cached-runtime fallback (the source has one). The graph service then fails with "No such file or directory". I restored the runtime the same way `boot.sh reseed_runtime` does (copy from `~/Library/Caches/semio/runtimes/bun/<digest>` into `.cache/b/t/m/bun/<digest>`). Reinstalling the launcher would remove this trap; not done.

`repo graph --graph-policy=fresh` then sealed generation 0 (6065 projects), exit 0.

## Scheduler conflict (blocked tool promotion)

`🗓️scheduler/⚖️placement/🟦️.ts` now equals the incoming revision (successor of the local one: it contains the coordinator sparing and adds `placementBookedMegabytesV1`; its recovery rule for plain actions is narrower than the local one). `⚖️placement/🗣️standing/🧪️tests/🐍️.py` merged with the incoming oracle rule. Originals in `merge/originals`. Placement and standing tests pass (4 and 9). Promotion turned green right after; a later attempt is blocked again (37 live files differ, not examined).

## Other test results

- Holder, move and bare-mount tests: 23 pass, 1 file does not load (`🔎️holders/🧪️tests/🟦️.ts` imports `leaseBusyFailureV1`, which `🔒️leases/🟦️.ts` does not export: half-arrived, not touched).
- All scheduler tests: 138 pass, 6 fail (refusal scope `not-ready` worker against expected kind, two refusal-reason cases, drain test without a provisioned Python; half-arrived or environment, not touched).
- `🕹️gis-map-process/🟦️.ts` imports `validateAndPublishTrustedStdioGisCandidate`, renamed to `validateAndPublishTrustedCandidate` (lazy route, does not affect the Norm check; not touched).

## Files changed

- `🧰️framework/🔨️modules/🏃️process/🔒️leases/🔎️holders/🟨️.mjs`, `🟨️.d.mts`, `🧬️schema/🔣️.json`: `relocating` request and `relocatableProgram` rule.
- same folder `🧪️tests/🗂️partition.json`, `🗂️partition.py`, `🗂️partition.test.ts`: five shared cases, Python oracle.
- `🧰️framework/🔨️modules/🏃️process/🔒️leases/🚚️moves/🟦️.ts`: moves ask with `relocating`.
- `…/🗓️scheduler/⚖️placement/🟦️.ts`, `…/⚖️placement/🗣️standing/🧪️tests/🐍️.py`: merge (above).
- `…/🔌️plugin/🖥️host/🧪️tests/🔬️component-group-lifecycle/🦀️.rs` (new), `…/🏛️guest-laws/🦀️.rs`, `…/🏛️guest-laws/📦️packages/🦀️rust/Cargo.toml`, root `Cargo.lock`: the group lifecycle laws.
- `🌎️hub/🧩️compositions/📕️norm/🧪️tests/♻️group-lifecycle/🔣️.json` (new): the group.

Machine state: tools partition reborn (`.cache/b/t`, old content set aside as `t-stranded-…`, since collected), graph partition born, runtime copy restored. 14 GiB free at the end; my cargo outputs are in the shared lanes and are left to `repo cache gc`.

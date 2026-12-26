# 🕳️ Missing targets: six fixtures from g1-m03 and a permanent alarm (25/26 December, hub g1-server)

## A. Fixtures (`~/.local/share/semio/fixtures-return-stage`)

Read from g1-m03 with `fleet mesh call g1-m03 read` only (nothing else was run there). The sha256 of the decoded bytes matched m03's value for every file read.

| Fixture | Hub test with it | Verdict |
|---|---|---|
| `fleet-fetch/🐍️uv/🧪️tests/🎟️claim-lifecycle.json` | 3 pass, 0 fail | **taken**. m03's test is newer but only adds a pointer test; the use of this fixture is unchanged |
| `cache-gc/🧪️tests/🛡️snapshot-guard/namespace.json` | 3 / 0 | **taken**. Test identical on m03 |
| `graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🔣️.json` | 2 / 0 | **taken**. Test identical |
| `graph/📥️load/📌️plan-pin/🧪️tests/🔣️hold.json` | 9 / 0 | **taken**. Test identical |
| `bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🐍️python.json` | 4 / 0 | **not taken**. Same write time as m03's newer test; it carries `refused` expectations the hub test never reads |
| `custody/🧪️tests/🔁️churn/member-identity.json` | 3 / 2 | **not taken**. The test fails: the hub's `🗂️workspaces/🦀️cargo/🟦️.ts` lacks `assertMembershipManifestsCurrentV1(root,identities)` (m03's has it) and `member-identity.schema.json` is absent on the hub (m03 has it). The failure is before the fixture rows are used |

All four taken files came from g1-m03. Command: `repo stage test ~/.local/share/semio/fixtures-return-stage --language=en -- <six tests>`, exit 1 (because of the churn test), 594 s. The stage now holds only the four.

For the user about m03's other work: its churn test, `member-identity.schema.json` and cargo `🟦️.ts` belong together; the hub's `🟦️.ts` is newer by time than m03's but lacks the call, so it must be merged, not overwritten. m03 also holds newer uv and dependency-recovery tests (uv adds `🎟️pointer.json`).

## B. Alarm (`~/.local/share/semio/missing-target-alarm-stage`, 17 files)

### Design
- `🚧️limits/🕳️missing-targets/`: scan of TypeScript imports (the land gate's scanner and resolver), Rust `mod` (with and without `#[path]`, inline modules included), `include!`/`include_str!`/`include_bytes!` (also below `CARGO_MANIFEST_DIR`, resolved from the crates that really load the source, following mounts to the crate roots) and Cargo target, build, path-dependency, patch and member paths.
- Extends what existed: `🧭️module-paths` gains `moduleDeclarationsV1` (plain mods), reads `\u{…}`/`\x..` in literals and leaves template (`@MODULE@`) and `cfg_attr(path)` mounts unjudged.
- Dropped: ignored sources and targets (`git check-ignore --no-index`, read only), targets outside the checkout, `🧫️fixtures` sources, comments and strings (tokenizers).
- Holder: the newest journal put or delete of a candidate path in the last 7 days.
- Run by the existing `health` sidecar role, only on the machine that is its group's store (topology), at priority 19 in its own process, at most hourly, only when `healthBusyV1` is false and load per core is at most 1.5; 1800 s limit, cancelled with the role. It writes only `<store>/v1/origins/<hub>/missing-targets.json`. It places and deletes nothing.
- `repo fleet status`: read beside the compile health records (no new reader), findings `missing-target`, `missing-target-sent`, `missing-target-deleted`, `missing-targets-more`, `missing-targets-stale`, English and German; TypeScript and Rust twins.
- Second implementations: `🧪️tests/🐍️.py` (own scan), the fleet status Python oracle (finding texts), Bun's import scanner; schema checked with Ajv too.

### Commands and results
| Command | Exit | Result |
|---|---|---|
| `repo stage test <stage> -- …/🕳️missing-targets/🧪️tests/🟦️.ts` | 0 | 10 pass, 196 expects (132 s with overlay) |
| same stage, plus `…/🚢️fleet-status/🧪️tests/🟦️.ts` (on batch 3's schema and oracle) | 1 | alarm 10/10; fleet status 50 pass, 3 fail, 2 skip. The 3 (command prints, backlog, heal audit) are also red on live |
| `repo test-file …/🚢️fleet-status/🧪️tests/🟦️.ts` (live, without the stage) | 1 | 44 pass, 9 fail |
| `…/🚧️limits/🧪️tests/🧭️module-paths/🟦️.ts`, live and staged | 1 | 3 pass, 2 fail on both (same two names). Staged run predates the template/`cfg_attr` change |
| `…/🛰️sidecar/🧪️tests/💤️rest/🟦️.ts` staged | 0 | 7 pass |
| `…/🏥️compile-health/🧪️tests/🟦️.ts` staged | 0 | 10 pass |
| `rustc --emit=metadata` on the nested-module fixture | 0 | confirms the nested inline paths |

A request to run a baseline on a worker found none free for 2.5 min; I cancelled my own request and ran it locally.

### Live tree
Final code, read only, nothing published: 100137 files, **43 findings** (23 include, 12 import, 7 module, 1 manifest). Scan 204 s plus 1.2 s journals at nice 19 with load about 70 (earlier runs 226 to 257 s).

- False positives: **0 of 43** found. Each target is absent and named by a real statement; the Python twin finds the same 43.
- Found and fixed on the way: 3 of 46 in the first run (2 template mounts, 1 wrong `CARGO_MANIFEST_DIR`), 16 wrong includes in an intermediate version (crate elsewhere), an import leaving the checkout that stopped the run, and 16 extra hits of the Python twin (escaped specifiers).
- Inline modules: the 10 viewer/editor `🔋️energy` hits of `rustmods.py` are not reported. The two `selection/🧮️kernel` mounts (`../📐️geometry`, `../🏗️building`) are **not** artefacts: they are top-level, and `rustc` on `selection/🦀️.rs` fails with `couldn't find file …/🧮️kernel/../📐️geometry/🦀️.rs`. The `🌦️.epw` include is also absent. Energy was not touched.
- 9 findings sit in sources that the mount graph does not reach from any crate (5 in brep `🧪️tests/…unit`, the energy `.epw` test, arc-custody, the `pre733` archive, one infinite board test): really absent, but possibly never compiled.
- 1 finding(s) come only from a stray `🟦️.ts` at the repo root (tracked at HEAD, a misplaced copy of a test).
- **No machine is named for any of the 43**: no journal of the last 7 days has them. A file that only exists unpublished on one machine is invisible to the fleet store.

  - manifest: `✏️s/🔌️plugins/📕️norm/🚪️io/🧪️tests/🔬️exactness/🦀️.rs` ← `✏️s/🔌️plugins/📕️norm/🚪️io/📦️packages/🦀️rust/Cargo.toml`
  - module: `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧭️selection/🏗️building/🦀️.rs` ← `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧭️selection/🧮️kernel/🦀️.rs`
  - module: `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧭️selection/📐️geometry/🦀️.rs` ← `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧭️selection/🧮️kernel/🦀️.rs`
  - module: `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️descriptor-parity/🦀️.rs` ← `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs`
  - module: `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️semio-hubs/🧪️tests/🦀️.rs` ← `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️semio-hubs/🦀️.rs`
  - import: `🔣️.json` ← `🟦️.ts`
  - module: `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/📦️original/🧪️tests/🦀️.rs` ← `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/📦️original/🦀️.rs`
  - include: `🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🫳️borrowed/📄️string-token/🔣️.json` ← `🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🫳️borrowed/📄️string-token/🦀️.rs`
  - include: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🔣️raster-source-range.tsv` ← `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`
  - include: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🔣️raster-texture-reuse.tsv` ← `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs`
  - include: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🔣️decode-shape.tsv` ← `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🦀️.rs`
  - include: `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📐️cad-exchange/🔣️.json` ← `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-document/🧪️tests/🔬️unit/🦀️.rs` (+1)
  - include: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/🔣️cancel-mid-kernel.json` ← `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/📣️retained-notices.rs`
  - include: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/🔣️corner-radii.json` ← `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/📣️retained-notices.rs`
  - include: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/🔣️one-step-law.json` ← `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/📣️retained-notices.rs`
  - include: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/🔣️retained-notices.json` ← `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/📣️retained-notices.rs`
  - include: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/🧰️original-support.rs` ← `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/📣️retained-notices.rs`
  - include: `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw` ← `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🌦️weather/🛰️station/🧪️tests/🔬️unit/🦀️.rs`
  - include: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🧪️tests/🔬️unit/raster-admission.json` ← `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🧪️tests/🔬️unit/🦀️.rs`
  - include: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🧪️tests/🔬️unit/raster-framing.json` ← `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🧪️tests/🔬️unit/🦀️.rs`
  - include: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/🧪️tests/🧫️fixtures/🧱️material-library/🔣️.json` ← `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🚪️io/🗃️natural/🧱️mtl/🧪️tests/🔬️unit/🦀️.rs`
  - include: `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🧪️tests/own-recovery.json` ← `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🧪️tests/🦀️.rs`
  - import: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🏃️runner/🔣️.json` ← `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🏃️runner/🟦️.ts`
  - include: `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️checkout.tsv` ← `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🦀️.rs`
  - include: `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️raster-upload-handoff.json` ← `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🦀️.rs`
  - include: `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️scratch.tsv` ← `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🦀️.rs`
  - include: `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-engine-unit/🎭️scene-host-overlay-body-and-frame-laws/🔣️funded-scene-turn.tsv` ← `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-engine-unit/🎭️scene-host-overlay-body-and-frame-laws/🦀️.rs`
  - module: `🧰️framework/🔨️modules/🗣️dsl/🎟️work/🧪️tests/📥️bank/🦀️.rs` ← `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🗄️owned-receiving-pre733/intrinsic.rs` (+1)
  - module: `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/🎟️work/🧪️tests/📥️bank/🦀️.rs` ← `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛬️receive/🧪️tests/🦀️.rs`
  - include: `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/���️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🗂️expanded/🛬️receive/🎟️work/📐️.json` ← `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/���️board/🔌️ports/➡️directed/🧬️schema/🖼️presentation/🗂️expanded/🛬️receive/🎟️work/🧪️tests/🦀️.rs`
  - include: `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔬️quick/🧫️fixtures/framework-actions.json` ← `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔬️quick/🦀️.rs`
  - include: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🔣️prepared-rasters.json` ← `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs`
  - import: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏳️operation-progress/🧬️schema/📶️percentage.json` ← `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏳️operation-progress/🧪️tests/🟦️.ts`
  - import: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts`
  - import: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.schema.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts`
  - import: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🐍️uv/🧪️tests/🎟️claim-lifecycle.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🐍️uv/🧪️tests/🟦️.ts`
  - import: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/📌️plan-pin/🧪️tests/🔣️hold.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/📌️plan-pin/🧪️tests/🟦️.ts`
  - import: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🔣️lookup.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🟦️.ts`
  - import: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🔣️.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🟦️.ts`
  - import: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🐍️python.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🟦️.ts`
  - import: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/namespace.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/🟦️.ts`
  - import: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🔁️churn/member-identity.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🔁️churn/🟦️.ts`
  - include: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🛡️protection/🧪️tests/native-backends.json` ← `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🧪️tests/🦀️.rs`

## Overlaps
- `common-batch-3-stage`: fleet status `🧬️schema/🔣️.json` and `🧪️tests/🐍️.py`. My copies are rebuilt on batch 3's versions (three-way merge, no conflict, none of its lines removed) and their stage base is batch 3's content, so **my stage lands only after batch 3**. Live was not touched.
- `store-serving-alarm-stage` (pending): fleet status `🟦️.ts`, readers, schema.
- `guard-alarms-stage` (its base is stale): the `health` role. It turns the single round into a watch loop; the hook (`missingTargetsLoopV1` beside the round) must then sit beside that loop.
- Older pending stages touching the same fleet status files: `guard-status`, `health-refused`, `health-ts`, `health-rust`, `fleet-status-promotion-row`, `fleet-status-reds`, `health-yield-checked`, `bundle-b-return`, `common-batch-1/2`. Whether they are still wanted is not known to me.
- The `missing-half` module (live, not running) detects a subset of this; `guard-alarms-stage` rewrites it, so I left it alone. It should later call this scan's readers.

## Still to run (stopped on request: a release build needs the hub)
1. `repo stage typecheck ~/.local/share/semio/missing-target-alarm-stage` (never run; no test loads the changed `health` role).
2. **Rust twin not compiled** (`📥️readers/🏥️health/🦀️.rs`, `🔎️findings/🦀️.rs`): only parsed with `rustfmt`. Compile and run the fleet status Rust tests; the landing's Rust gate does the former.
3. `repo stage test` of `module-paths`, `💤️rest` and compile health again after the last edits.
4. After batch 3 has landed: fleet status tests once more.
5. After landing: see on the hub that the role takes a turn and `repo fleet status` shows the findings. At the current load (about 70 on 10 cores) the turn will answer "no room" every time, and no `stale` finding appears until a first report exists.

## Claims
Agent name `missing-alarm` on the staged paths; they end by themselves after two hours. No git command that changes anything, no restart, sync or kill of foreign processes. My own queued `fleet run` was the only process I ended.

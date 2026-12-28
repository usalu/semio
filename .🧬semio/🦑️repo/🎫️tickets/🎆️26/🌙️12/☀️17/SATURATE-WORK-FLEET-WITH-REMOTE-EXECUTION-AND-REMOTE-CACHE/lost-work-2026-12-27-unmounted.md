# 🔌️ Module files nobody mounts: three proposals

Each was found because a set-aside version mounts the file and live does not. I checked what replaced the mount. Nothing is changed by this file.

## 1. Repo CLI commands: keep live (nothing was lost)

| Side | What `⌨️cli/🧭️repo-cli/🦀️.rs` does |
|---|---|
| live (committed 22 December) | takes `session`, `compiler_ingress`, `build_request`, `leases`, `graph_reset`, `land_status`, `land_stage`, `serve_status`, `rust_change`, `test_rust` from their own crates (`pub use semio_framework_repo_… as …`) |
| set-aside (m06, m07, m10, m15 to m18, m20, m21) | mounts the same ten source files with `#[path]` |

The set-aside form is the one from before the CLI was split into crates; all ten names have a crate on live. **Decision: none. Keep live.**

## 2. Replication retained diagnostic (`🎮️mutation/🧳️retained/⚠️diagnostic`): keep live, unless the split is wanted

| Side | Root file | Modules mounted |
|---|---|---|
| live (322 lines, committed 22 December) | holds preparation, parts, target and text itself | `number`, `list`, `🪧️render`, `transfer` |
| m16, m02, m07 (20 December, ~270 lines) | intermediate | `list`, `parts`, `text` |
| m21 (21 December 04:24, 34 lines) | only mounts and re-exports | `list`, `message`, `message_size`, `number`, `owned_target`, `parts`, `preparation`, `🧑‍🎨render`, `segments`, `slot`, `target`, `text`, `utf8` |

m21 is a split of the same public names (`RetainedDiagnosticSpec`, `…Part`, `…Target`, `…Preparation`, `…List`) into twelve files, with a `utf8` and a `segments` part the live root does not have as modules. The files are on live, unused (about 140 KB). Live compiles (checked in the FEM run of 01:00) and its callers use only `Preparation` and `Spec::fixed`.
- **Keep live** (proposed): nothing breaks; the unused files should then be deleted.
- **Take m21**: replace the root by its 34 lines. Not compiled, and m21's test file (`owning.rs`, +14 lines) comes with it. Take it only if its author's split is still intended.

## 3. brep engine constructors (`🧊️3d/📐️brep/⚙️engine`): keep live (nothing was lost)

| Side | Where `primitive-and-curve-constructors` and `native-publication` are mounted |
|---|---|
| live (committed 24 December) | `⚙️engine/🗃️session/🦀️.rs` mounts both |
| m02 (22 December 21:03) | the engine root mounts them, with `mesh_publication`, `shape_exchange` and others |

Live moved the mounts into the session module; my first scan missed that. **Decision: none. Keep live.**

## 4. Run space bundle `generation` (`🏃️run/🗃️space-bundle`): keep live for now; m06's author or the user decides

| Side | State |
|---|---|
| live (22 December 16:52) | 291-line root, no `generation` mount; `🏷️generation/🦀️.rs` (343 lines: immutable run generations selected by one atomic head) and `🧪️run-generation.json` with its schema lie beside it |
| m06 (19 December 21:28, +107 −170) | mounts the module; older than live's root and conflicting |

Nothing on live uses it, and no commit ever mounted it. **This can be a real loss** (module and fixtures arrived, the wiring did not), but the only wiring I have is older than live. Restoring it needs a hand merge into the newer root.

## 5. flow draw extension `text`: keep live (nothing was lost)

| Side | State |
|---|---|
| live (commit of 23 December 23:15) | the text reply is its own crate `semio-s-plugin-flow-draw-text` (`📡️text/📦️packages`), which the draw crate depends on |
| m22 (22 December 15:31), m02 (23 December 01:02) | mount `📡️text` as `mod text_scene_wire` inside the draw crate |

The older form. The 13 other draw files of m02 and m22 are older than that commit too. **Decision: none.**

## 6. native-build owned growth `delivery`: keep live (no caller)

| Side | State |
|---|---|
| live root (20 December 17:03) | the sending side only; mounts neither delivery module |
| m21 (20 December) | mounts `📨️delivery` (file dated 21 December) |
| m18 and others (20 December) | mount `🔌️delivery` |

Two different reading sides lie on live (`🔌️delivery` 20 December, `📨️delivery` 21 December); nothing calls `read_child_input`. **Decision: which file to delete**; the newer is `📨️delivery`. No build depends on it.

## 7. window-kits chart: restore (real loss, staged)

`🔌️plugin/🪟️window-kits/📈️chart/🦀️.rs` on live is a two-line placeholder ("Local stand-in: `window-kits` mounts this module but its source never reached this machine. The original wins.", commit of 25 December). m01 set aside the original (241 lines, 24 December 17:24). It has every name the live `🎯️readout` module and the chart test use. `lost-work-chart-kit-stage` holds the original plus one mount I wrote (`pub mod readout;`, which the energy editor's `chart_kit::readout` needs). Not compiled.

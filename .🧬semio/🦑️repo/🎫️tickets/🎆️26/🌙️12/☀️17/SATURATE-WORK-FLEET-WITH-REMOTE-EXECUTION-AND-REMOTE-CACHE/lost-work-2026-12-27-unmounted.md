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

## Not examined

Run space bundle `generation` (m06), flow draw extension `text` (m02, m22), native-build owned growth `delivery` (m21 `📨️`, m18 `🔌️`: two different files), window-kits chart tests (m01).

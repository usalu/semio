# 🔎️ Descriptor Audit (read-only)

Scope: checked-in `🔣️.json` descriptors under `🌎️hub` and the `🧩️component/🔣️.json` descriptors across the repo, the `describe` process state, and the `components` target in `📋️project.json`. No source edits, no git, no builds.

Script: `🐍️label-audit.py` (ticket folder). Output: `🗑️generated/label-audit.txt`.

## 1. Label audit

Scanned 266 descriptors under `🌎️hub` plus component descriptors elsewhere (`✏️s/🔌️plugins/...`).

| Status | Count | Meaning |
| --- | --- | --- |
| matrix | 41 | every `label` in the manifest is an object (`native`/`reuse`) |
| mixed | 38 | manifest-level `label` is a matrix, but some nested `label` is still a plain string |
| plain | 4 | only fixture files, nested `label` strings (see below) |
| no-label | 183 | no `label` in the manifest |

Top-level `manifest.label` only, for the 74 `🧩️component/🔣️.json` descriptors:
- 73 are matrix (`native`/`reuse`), matching the schema in `🛂️manifest/🧬️schema/🟦️.ts` (`inputOnly(record, ["native","reuse"], "InputLabel")`).
- 1 is a plain string: `🌎️hub/🧩️compositions/📸️remodel/🧩️component/🔣️.json` (mtime 2026-11-29 01:25).

Plain-string nested labels worth a look (may be legitimate, to verify against the schema):
- `manifest/topicContributions/*/payload/label` in 38 `flow`, `process`, `cad`, `playbook`, `imperative`, `sourcing` extension descriptors under `✏️s/🔌️plugins/...`.
- `manifest/apps/0/windowKinds/0/options/measures/*/label` in `🌎️hub/🧩️compositions/🗒️note/🧩️component/🔣️.json`.
- Fixtures: `🌀️procedural`/`🀄️wfc` `close-ladder` (sessions), `🌍️gis` `hub-edit-durability` (lanes), `🗄️stdio` `editor-catalog` (snapshotEdits).

## 2. Plugin descriptor currency

Plugins named in the status doc (stdio, note, gis, cad), checked-in top-level label shape and mtime:

| Plugin | Descriptor | Top-level label | mtime |
| --- | --- | --- | --- |
| stdio | `🌎️hub/🧩️compositions/🗄️stdio/🧩️component/🔣️.json` | matrix | 2026-11-27 16:42 |
| note | `🌎️hub/🧩️compositions/🗒️note/🧩️component/🔣️.json` | matrix | 2026-11-28 23:43 |
| gis | `🌎️hub/🧩️compositions/🌍️gis/🧩️component/🔣️.json` | matrix | 2026-11-27 12:10 |
| cad | `🌎️hub/🧩️compositions/📐️cad/🧩️component/🔣️.json` | matrix | 2026-11-27 11:36 |

Findings:
- None of the four has a plain top-level label. Their shape is current with the schema.
- Content currency cannot be confirmed without running `describe`. The `🛂️manifest` directory has 16 files newer than the stdio descriptor and 7 `.rs` files newer than the note descriptor (for example `🧱️app-surface/🦀️.rs`, `🕹️actions/🧰️utilities-commands-and-tools/🦀️.rs`, `🧪️tests/🔬️app-label/🦀️.rs`). The note and gis/cad descriptors may therefore lag the source.
- Stale plugin in the hub: `remodel` (plain top-level label).
- The status doc's "73 plugins skipped" does not match the checked-in state: 73 of 74 component descriptors already hold matrix labels. The skip cause is therefore not the checked-in hub descriptors. The skip logic was not located in this audit (`🧰️framework/🔨️modules/🔌️plugin/📇️registry` does not exist at that path), so the registry skip reason is unverified.

## 3. Running describe

- `ps aux | grep describe` returned no processes. `describe` is not running.
- Latest describe logs in `🗑️generated`: `describe-all-v6.txt` ended with `exit status 130`, and `describe-all-v2.txt` ended with a SIGTERM. Neither has skip lines.

## 4. Regeneration target

`📋️project.json` target `components`:
- executor `repo:script`, command `repo ./📜️script.ts components`, `forwardAllArgs: true`, `cache: false`, side-effecting (`mutates-workspace`).
- `dependsOn` stopgaps:
  - `@semio-tech/os-plugin-describe-rs:build`
  - `@semio-tech/os-plugin-native-transpile-rs:build`
  - `@semio-tech/framework-plugin-web:support`
  - `@semio-tech/flow-plugin:graph-generate`
  - `@semio-tech/stdio-plugin:composition-prepare`
  - `@semio-tech/stdio-plugin:composition-prepare-catalog-definition`
- The status doc says the flow `graph-generate` and stdio `composition-prepare` entries were added as stopgaps for missing generated inputs. The native-build preparation fix (see status doc) should make them removable once a run succeeds.

## Summary

- 266 descriptors scanned: 41 matrix, 38 mixed, 4 plain, 183 no-label.
- 74 component descriptors: 73 matrix, 1 plain (`📸️remodel`).
- Plugins stdio, note, gis, cad: shape is current. Content currency is unverified and note, gis and cad may lag the `🛂️manifest` source.
- `describe` is not running.
- Regeneration target: `📋️project.json` `components`, with six `dependsOn` entries.

## Remodel regeneration deferred

- Target: `📸️remodel` descriptor (`🌎️hub/🧩️compositions/📸️remodel/🧩️component/🔣️.json`, `🛂️.descriptor.semio`), regenerated with `repo run workspace:components -- describe remodel`.
- Status: cancelled. The run started about 18:14 CET and waited about 2h10m on the repo graph service and host memory, with no build progress past the graph-slice stage. It was cancelled with SIGINT on the coordinator's request so it would stop competing with the critical-path builds. It exited with `EXIT=130`, leases released, and no child processes were left.
- Outcome: the checked-in descriptor still has the plain string label `"Remodel"`, while the source `🦀️.rs` uses `LocalizedLabel::native("Remodel", "Umbau")`. The descriptor was not hand-edited and is still stale.
- Next step: rerun `describe remodel` once the graph service is idle.
- Log: `🗑️generated/describe-remodel.txt` in this ticket folder.

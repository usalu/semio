# 🧾 Hub descriptor of `stdio-bim`: regeneration, duplicate hosted rows, schema

Scope: read-only investigation. No file was edited, no build, cargo or `repo run` was executed, and no mutating git command was run. The only write is this report.

Paths below are relative to `/Users/ueli/Documents/semio/`. `🔣️.json` is `🔣️.json` and `🛂️.descriptor.semio` is the pack.

## Summary

- The bim descriptor pair is written by `repo run workspace:components describe stdio-bim` (the root `components` target), not by `✏️s/🧑‍💻dev` `generate`.
- The duplicate rows come from the emitter's `hosted_kinds()`, which maps every document codec of a hosted artifact to a row with no de-duplication. The ifc artifact declares six codecs, four of which share the schema `stdio.ifc.2x3`, so the committed file gets four identical rows. The working tree has an uncommitted fix (de-dup by schema) that makes the current assembly emit one row; the committed `🔣️.json` predates it.
- No freshness check flags the stale file. The only check that compares the committed bim descriptor with the assembled plugin is the test `registered-surfaces`, which fails as expected. `channel-version check-descriptors` checks only the channel pin. The freshness module exempts the owner-root `🔣️.json` and `🛂️.descriptor.semio` from its source walk on purpose.
- Sibling extensions have the same duplication pattern (see section 3).
- Nothing in the repo schema declares uniqueness for `hostedArtifactKinds`. Uniqueness is enforced only consumer-side (trusted-catalog validator) and in a code path that the builder does not use for rows.

## 1. Which command regenerates the pair

### Regeneration target

- Root project target `components`: `📋️project.json` runs `repo ./📜️script.ts components` with `forwardAllArgs`, so `repo run workspace:components describe <plugin-id>` is the form the repo itself prints (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧩️os/🟦️.ts:45`: `build it: repo run workspace:components describe ${pluginId}`).
- Usage and semantics: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🎛️commands/🚀️release/🟦️.ts:36-46`. The doc comment says `components describe <plugin-id…>|--all [--profile release|prototype] [--facet model|browser]` "writes the committed semantic descriptor pairs from freshly built bytes". The subcommand guard is at line 45.
- Dispatch: `…/🚀️release/🟦️.ts:62-64` calls `describeComponentsV1`, defined at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts:265-273`. It runs the driver with `describeMode: "write"` (line 271). It throws if the requested profile does not match the build mode (line 267).
- The bim plugin id is `stdio-bim` (`🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🦀️.rs:` `.plugin` label/ID, and the descriptor `manifest.pluginId`).

Exact command for the stdio-bim extension:

```
repo run workspace:components describe stdio-bim
```

If the dev uses the prototype profile, the form printed by the channel check is:

```
repo run workspace:components describe stdio-bim --profile prototype
```

The `--profile` must match the build mode, otherwise line 267 throws.

Write path: `describe` produces the pair in `🧩️component/` through `write_descriptor_pair_atomic` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛂️descriptor-emission/🦀️.rs:350-369`), called from `describe_model_component` (line 557, call at line 582). Both files are written in one transaction (pack and json temp files, then rename).

### What does not regenerate it

- `✏️s/🧑‍💻dev` target `generate` (`✏️s/🧑‍💻dev/📋️project.json`): `dependsOn` is `generate-stdio-format-claims` and `@semio-tech/framework-os-dev:channel-version-descriptors-check`. Its `outputs` are `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`, and its command is `repo ./🧩️catalog/📣️publication/📜️script.ts generate`. That script (`✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts:9-14`) routes to `GenerateScript` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts:374`, which renders catalog files (`renderCatalogFiles`, line 310). It does not call `describe`. So `generate` does not refresh the hub composition descriptors.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🛂️descriptor/🟦️.ts` (78 lines) only lists `🔣️.json` and `🛂️.descriptor.semio` among publication files (line 62). It is not the writer.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏗️component-build/🟦️.ts:20-25` (`DescriptorBuildScript`) calls `ensureFreshDescriptorEmitterV1`. That builds the describe tool, not the bim plugin's pair.
- `🖨️describe/🛂️descriptor-emission/🦀️.rs` is the emitter binary's `describe` path. It is the writer, but it is run by `components describe`, not by a standalone target.

## 2. Where the duplicate rows come from

### How the rows are built

1. The bim plugin hosts the ifc runtime with `runtime_host_artifact(...ifc_catalog::assembly()?.into_runtime()?)` (`🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🦀️.rs:33`) and the bcf runtime with `host_artifact` (line 34).
2. The ifc declaration is built in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🧩️composition/🦀️.rs:33-53`. It calls `document_codec_bare` six times (lines 45-50):
   - 45: schema `STDIO_IFC_DOCUMENT_SCHEMA` (`stdio.ifc`)
   - 46: `IFC4X3_DOCUMENT_SCHEMA` (`s.stdio.ifc@4x3/*`)
   - 47, 48, 49, 50: `STDIO_IFC2X3_DOCUMENT_SCHEMA` (`stdio.ifc.2x3`), once each for dialects `*`, `cv20`, `sav`, `cobie`
3. `ArtifactDeclaration::hosted_kinds()` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧮️codec-spec-and-capability-sources/🦀️.rs:231-234` in HEAD) maps every codec to a `HostedArtifactKind { id, schema, owner }`. HEAD has no de-dup, so the four `stdio.ifc.2x3` codecs give four identical rows.
4. The builder appends those rows without de-dup, once per hosted declaration: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🦀️.rs:764-767` (`plugin.manifest.hosted_artifact_kinds.extend(rows)`). The only duplicate guard in the builder is at lines 697-703, and it keys on the declaration's definition identity (one kind hosted twice), not on rows. So it does not catch repeated schemas inside one declaration.

Result at HEAD (9c8a98ec, the commit that last changed the file): six ifc rows (1 + 1 + 4) plus one bcf row = 7 rows. That matches the committed and working-tree `🔣️.json` exactly (verified with python3 `json`: `stdio.ifc` x1, `s.stdio.ifc@4x3/*` x1, `stdio.ifc.2x3` x4, `s.stdio.bcf` x1).

### The working tree already has a partial fix (uncommitted)

- `🧮️codec-spec-and-capability-sources/🦀️.rs` mtime 2026-11-28 14:23:38. The working tree version (lines 233-238) de-dups with `BTreeSet` keyed by codec schema: `document_codecs.iter().filter(|codec| schemas.insert(codec.schema.as_str()))`. HEAD does not have this. Git status shows the file staged as modified (`M`).
- With that fix the current assembly (`semio_hub_stdio_bim::plugin()`) yields one `stdio.ifc.2x3` row, matching the failing test's "assembled" side. The committed json still has four.
- The builder (`🏗️builder/🦀️.rs`, mtime 2026-11-28 17:29) has no de-dup of its own (lines 764-767 unchanged).

### The committed 14:43 json

- `🔣️.json` worktree mtime 2026-11-28 14:43:44. It still has the duplicate rows, so it was not produced by an emitter run that used the 14:23 de-dup.
- Its only diff from HEAD is the `label` shape (plain string at HEAD, `LocalizedLabel` `{native, reuse}` in the worktree). So it was written by a describe build with a different framework label shape than HEAD.
- `🛂️.descriptor.semio` mtime is 2026-11-26 05:52:29. The emitter writes the pair atomically (`🛂️descriptor-emission/🦀️.rs:350-369, 582`), so a `.semio` older than the 14:43 json is not what this code path produces. The json was likely written separately (another replica or an old copy). This is an inference from the mtimes and the atomic write code, not verified against the replica logs.

### Sibling extensions have the same duplicates

Working-tree `🧩️component/🔣️.json` of each `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/*` (python3 `json`, duplicate count = rows minus distinct rows):

| extension | hosted rows | duplicate rows |
|---|---|---|
| media | 4 | 0 |
| bim | 7 | 3 |
| office | 10 | 6 |
| pdf | 2 | 0 |
| binary | 5 | 1 |
| mesh | 5 | 0 |
| image | 11 | 4 |
| cad | 10 | 7 |
| semio | 19 | 0 |

Duplicates are systemic in the committed hub descriptors, not specific to bim. The same mechanism (one row per codec, no de-dup) explains all of them.

### Why the duplicate kind-level check did not catch it

`registration/📇️registration/🦀️.rs:605-621` (`host_foreign_surface_kinds`) de-dups `hosted_artifact_kinds` by `(id, schema)` (line 616), but only for kinds coming from `app.artifact_kinds` of foreign owners. It does not run on rows produced by `hosted_kinds()`.

## 3. Freshness check

- `🏗️build/🔍️freshness/🟦️.ts` checks staged modules against source mtimes ("source-newer"). It deliberately exempts the owner-root `🔣️.json` and `🛂️.descriptor.semio` (lines 12-22, `GENERATED_COMPONENT_OWNER_FILES` at line 22, used at lines 74 and 179). The comment says these files are build output rewritten by `components describe`, so counting them caused false stale reports. Consequence: no freshness check looks at the descriptor pair.
- `channel-version check-descriptors` (`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🏃️execution/🟦️.ts:28-38`) lists `*/🧩️component/🔣️.json` with `git ls-files` and calls `staleChannelDescribeOutputsV1` (`…/🔖️channel-version/🟦️.ts:77-82`). That function compares only `executionProtocol.appChannelVersion` with the pin. It does not compare hosted rows, so it does not flag this.
- `generate` depends on `channel-version-descriptors-check` (the same channel check) and `generate-stdio-format-claims`. Neither compares descriptor content.
- The check that should have caught it is the bim test `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧪️tests/🗂️registered-surfaces/🦀️.rs`, function `the_hosted_kinds_and_activations_match_the_committed_descriptor` (lines 62-69). It compares the Vec of `(id, schema, owner)` from the assembled plugin with the committed rows, so it fails when the committed file has six ifc rows and the assembly has three. This test is new in the working tree (git status `AM`), so the stale file was not covered before it existed.
- Other checks were not run; I did not find one that compares committed hub descriptors with fresh `describe` output.

## 4. Should duplicates be impossible by schema?

- The Rust type `PluginManifest.hosted_artifact_kinds: Vec<HostedArtifactKind>` (`🧰️framework/🔨️modules/🛂️manifest/🧾️plugin-manifest/🦀️.rs:69`) has no uniqueness attribute.
- No JSON Schema or WIT file in `🧰️framework` or `🌎️hub` declares `hostedArtifactKinds` or `hosted_artifact_kinds` (grep over `*.wit`, `*.json`, `*.proto`, `*.graphql`, `*.semio`). The only JSON schema touching descriptors, `🧰️framework/🔨️modules/🧬️schema/🔣️.json`, is generic and has no hosted-kind section.
- The TS generated type `🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts:939` is a plain `Array<HostedArtifactKind>`.
- Enforcement exists only consumer-side: `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧾️descriptor/🔍️descriptor-validation/🦀️.rs:59-62` rejects a repeated `(id, schema)` pair ("decoded manifest hosted kind is duplicated or also owned"). That runs on the decoded package descriptor (`validate_descriptor`, line 9). So a committed `🛂️.descriptor.semio` that carries duplicates would be rejected when the trusted catalog loads it. I did not decode the `.semio` pack to confirm whether it has duplicates; a byte count of `stdio.ifc.2x3` is not a valid row count.
- Conclusion: duplicates are possible by schema. Making them impossible would need a uniqueness rule on `(id, schema)` in the manifest type or a de-dup in `hosted_kinds()` (`codec-spec…/🦀️.rs:231`) plus the builder at `🏗️builder/🦀️.rs:764-767`, and a regenerated descriptor set. The working-tree `hosted_kinds` change is the first half of that.

## Notes

- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧩️component/🔣️.json`: HEAD = worktree rows (7, 3 duplicates). Worktree differs from HEAD only in the label shape (4 insertions, 1 deletion).
- While checking sibling project files, I briefly created and then removed `/Users/ueli/Documents/semio/.tmp-projects.txt` (net no change). A background grep (`b9wfgp1o2`) ran read-only and finished.
- Not verified: whether the replica daemon produced the 14:43 json from another machine; what `describe` build produced it; whether `🛂️.descriptor.semio` also carries duplicate rows.

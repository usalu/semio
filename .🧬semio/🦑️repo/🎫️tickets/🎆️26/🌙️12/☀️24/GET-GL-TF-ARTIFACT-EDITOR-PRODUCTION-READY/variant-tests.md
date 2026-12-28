# 🧪️ glTF variant tests and fixtures (slim components)

## Files changed

New, in `✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧪️tests/`:
- `🧪️component-selection/🟦️.ts` and `🔣️.json`
- `🪟️boot-catalog/🟦️.ts` and `🔣️.json`

Changed:
- `✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧪️tests/🚪️route/🟦️.ts`
  - It imported no test runner, so `repo test-file` refused it. It now holds two `bun:test` cases (route/entry, plugin catalogs).
  - Outdated `composeSpecificOsCatalogV1(...).rows` replaced by `preparedBootCatalog(...)` with its arguments, plus the variant guard and the virtual-module aliases (read from `🏗️builder/🌐️vite/📦️release.ts`).
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧪️tests/variant-components.test.ts`: glTF added to the manifest/Rust dependency law and to the component-profile law.
- `…/🔌️plugin/🖨️describe/🧩️component-stage/🧪️tests/prototype-target.test.ts`: both glTF components added.
- `…/🔌️plugin/📇️registry/🔎️discovery/🧪️tests/prototype-source.test.ts`: both glTF components added.
- `…/🔌️plugin/📦️model/🧪️tests/prototype-model.test.ts`: both glTF components added. The `ordinary dependency` row is skipped for glTF because glTF replaces `stdio` too.

## Tests run (`SEMIO_LANGUAGE=en repo test-file`)

| Test | Result |
| --- | --- |
| glTF component-selection | 5 pass, 0 fail |
| glTF boot-catalog | 1 pass, 0 fail |
| component-stage prototype-target | 3 pass, 0 fail |
| variant-components | 14 pass, 1 fail (`the glTF alternate uses its production component profile`, defect 1) |
| glTF route | 1 pass (route, picked file, entry, vite), 1 fail (plugin catalogs: `Unknown runtime component stdio-mesh`, defect 2) |

## Tests NOT run (edited, unverified)

- `prototype-source.test.ts`: prerequisite `@semio-tech/plugin-registry:generate` failed with `ENOENT … 🎭️variants/📋️forms/🌐️site/🔣️.json`.
- `prototype-model.test.ts`: exit 75 after about 6 minutes. The tool could not seal the live tree because `…/🔌️plugin/🏪️store/📥️installation/🧬️schema/📇️roster/🔣️.json` is missing, although `📥️installation/🟦️.ts:19` imports it.

For a few seconds these two runs overlapped: the first moved to the background at the shell's time limit and the second started. The second was stopped and later run again on its own.

## Defects and open findings (no non-test code changed)

1. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json:469`: the prototype `lean` list has `semio-hub-stdio-component` but not its replacement `semio-hub-stdio-gltf-owner-component`, so the glTF owner links differently from production. `semio-hub-stdio-dwg-owner-component` is missing too (by reading; no assertion covers DWG).
2. Catalog state, not source: `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json` is `[]`. A diagnostic run of the fresh projection also reported `stale-channel` (descriptor 25, host 28) for `stdio` and other Stdio plugins, and it had no `stdio-gltf` playground row. The catalog case stays red until the catalog is regenerated and the descriptors are described again.
3. `✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🧪️tests/🚪️route/🟦️.ts:62` reads `🏗️builder/🌐️vite/🟦️.ts`, which no longer holds the virtual-module aliases. Expected to fail; not run and not changed (no glTF content).
4. `✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧩️session-catalog/🟦️.ts:9`: `OPTIONAL_XLSX_PROGRAMS = ["stdio"]` also applies to glTF, whose `stdio` component owns the glTF artifact kind. A glTF session without it would be accepted. The new test does not assert either behaviour.

The glTF variant declares no `site`, so there is no glTF counterpart to the DWG/XLSX site tests.

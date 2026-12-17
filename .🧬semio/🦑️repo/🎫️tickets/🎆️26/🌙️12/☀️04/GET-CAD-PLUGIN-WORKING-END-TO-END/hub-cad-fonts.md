# Hub authenticated CAD acceptance: missing infinite fonts artifact

## Root cause
- Consumer: `withTrustedBootstrapFontV1` (Hub bootstrap bundle) reads the release font through `withInfiniteFontArtifactV1`, which opens `.cache/b/p/m/infinite/release/fonts/.semio-artifact.json`.
- Producer: `semio-os-infinite:fonts` (release). The target `os-hub-ts:test-authenticated-cad` had `dependsOn: []`, so its 18 tasks never included the producer. Only the dev-owner path pre-ran `ensureInfiniteFontPublicationV1`.
- The reader did a bare `lstat` and leaked a raw ENOENT.

## Fix
1. `🌎️hub/📦️packages/🟦️typescript/📋️project.json`: `test-authenticated-cad` now `dependsOn: ["semio-os-infinite:fonts"]`.
2. `...♾️infinite/🔤️fonts/👓️reading/🟦️.ts`: new `requireInfiniteFontPublishedV1` runs before the artifact is opened. An absent manifest raises the existing bilingual `missingProducedOutputV1("fonts", path)` refusal, which names the path and `repo run semio-os-infinite:fonts`.

## Tests
- `...👓️reading/🧪️tests/🟦️.test.ts` with cases in `🔣️.json` (`publication`): en and de refusal, `RepoErrorV1` code `missing`, no ENOENT; a published manifest passes.
- `🌎️hub/🧪️testing/🎛️run/🚪️acceptance/🧪️law.ts` with `🔣️cases.json` and schema `🧬️cases.json` (`dependencies`): the declared producers exist as real targets and are in `dependsOn`, checked with a SQLite `json_each` oracle.
- Result: both pass. The reading test is sealed (promoted).

## Follow-up: declared dependsOn missing from the executed closure (analysis, no code change)
- `cadPreGraphDependencyOwnerV1` is NOT the cause: it only returns the owner (`🌎️hub`) whose JavaScript dependencies are synced before the graph is read. It never defines a task closure.
- The producer is NOT the cause: `native-producer` (`assembly.rs`, `targets.rs`) keeps declared `dependsOn` and only appends generator contracts. Another `owner-command` target with declared `dependsOn` keeps it in the same nx graph.
- Evidence, edit at 16:58:37 CET, run PID 60181 started 17:03:
  - Derived project-config node `.cache/b/g/m/derived-nodes/n/197fefb0...json.br` (17:02) already holds `dependsOn: ["semio-os-infinite:fonts"]`.
  - The nx graph the run executed from, `.cache/b/n/m/nx/graphs/1a4bbf52523edd8f76e7/5768d2f50fb326b9bb50/project-graph.json` (17:06), holds the pre-edit 7 generator deps only. Its content is that of the whole sealed selection `selected/8a7e3a52...` (615 projects, sealed 16:12), which also lacks the dependency. It is the only `project.json` changed after 16:12.
  - A one-project selection sealed later (`selected/276ed785...`, 17:23) contains the new `dependsOn`.
- Conclusion: the run's plan pinned the previously sealed selection 8a7e3a52 and its nx graph publication projected it, although the derived node had already moved on. The defect is in how a sealed selection is validated/reselected after a `project.json` change (not located yet). A fresh `repo graph --graph-policy fresh` or a new selection is needed before the dependency shows up; `current` serves the old one.
- Not done: no code fix (root hop in the sealed-selection verification not isolated; no promotion per coordinator). Next step: add a test to the sealed selection verification that an edit of a member `project.json` invalidates its selection, then fix.
